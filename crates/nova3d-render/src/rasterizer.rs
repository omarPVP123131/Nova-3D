//! Triangle rasterization: edge-function coverage, perspective-correct
//! attribute interpolation, Z-buffering, fragment shader dispatch, and inline
//! shadow mapping (no postprocess reconstruction needed).

use crate::backend::RenderMode;
use crate::clip::ClipVertex;
use crate::framebuffer::Pixel;
use crate::shader::{shade_lighting, shade_lighting_with_visibility};
use nova3d_core::color::Color;
use nova3d_core::material::{Material, ShadeMode};
use nova3d_math::{Mat4, Vec2, Vec3, Vec4};
use nova3d_scene::light::Light;

/// Shadow context passed into the rasterizer for inline shadow computation.
pub struct ShadowCtx<'a> {
    pub map: &'a [f32],
    pub width: u32,
    pub height: u32,
    pub light_vp: Mat4,
    pub bias: f32,
    pub pcf: u32,
    pub darkness: f32,
}

/// A vertex that has passed the perspective divide and viewport transform.
#[derive(Clone, Copy, Debug)]
pub struct ProjectedVertex {
    pub sx: f32,
    pub sy: f32,
    pub depth: f32,
    pub inv_w: f32,
    pub world_pos: Vec3,
    pub normal: Vec3,
    pub uv: Vec2,
    pub color: Color,
}

#[derive(Clone, Debug)]
pub struct SetupTri {
    pub v: [ProjectedVertex; 3],
    pub material: usize,
    pub flat_normal: Vec3,
    pub shade_mode: ShadeMode,
}

pub fn project(cv: &ClipVertex, width: f32, height: f32) -> ProjectedVertex {
    let w = cv.clip.w;
    let inv_w = 1.0 / w;
    let ndcx = cv.clip.x * inv_w;
    let ndcy = cv.clip.y * inv_w;
    let ndcz = cv.clip.z * inv_w;
    let sx = (ndcx * 0.5 + 0.5) * width;
    let sy = (1.0 - (ndcy * 0.5 + 0.5)) * height;
    let depth = ndcz * 0.5 + 0.5;
    ProjectedVertex {
        sx,
        sy,
        depth,
        inv_w,
        world_pos: cv.world_pos,
        normal: cv.normal,
        uv: cv.uv,
        color: cv.color,
    }
}

#[inline]
fn edge(ax: f32, ay: f32, bx: f32, by: f32, cx: f32, cy: f32) -> f32 {
    (bx - ax) * (cy - ay) - (by - ay) * (cx - ax)
}

/// Sample the shadow map with PCF for a given light-clip-space position.
#[inline]
pub(crate) fn shadow_factor(sc: &ShadowCtx, world_pos: Vec3) -> f32 {
    let clip = sc.light_vp.transform_vec4(Vec4::from_vec3(world_pos, 1.0));
    if clip.w <= 0.0 {
        return 1.0; // behind light — no shadow
    }
    let iw = 1.0 / clip.w;
    let ndc_x = clip.x * iw;
    let ndc_y = clip.y * iw;
    let ndc_z = clip.z * iw;
    let frag_depth = ndc_z * 0.5 + 0.5;

    // FIX: Reject fragments outside the shadow map coverage — prevents
    // the "giant square shadow" artifact at scene edges.
    if ndc_x < -1.0 || ndc_x > 1.0 || ndc_y < -1.0 || ndc_y > 1.0 || ndc_z < -1.0 || ndc_z > 1.0 {
        return 1.0; // outside light frustum — fully lit
    }

    let su = ((ndc_x * 0.5 + 0.5) * sc.width as f32) as i32;
    let sv = ((1.0 - (ndc_y * 0.5 + 0.5)) * sc.height as f32) as i32;

    // Double-check bounds (paranoia).
    if su < 0 || sv < 0 || su >= sc.width as i32 || sv >= sc.height as i32 {
        return 1.0;
    }

    // Interior taps need no per-sample clamping. Specialize the common sizes,
    // preserving sample order, comparisons, and the final floating calculation.
    // The generic path retains the original edge and unusual-PCF behavior.
    #[inline]
    fn interior<const N: usize>(sc: &ShadowCtx, su: i32, sv: i32, depth: f32) -> i32 {
        let half = (N / 2) as i32;
        let mut shadowed = 0;
        let x = (su - half) as usize;
        let y = (sv - half) as usize;
        let w = sc.width as usize;
        for dy in 0..N {
            let row = (y + dy) * w + x;
            for dx in 0..N {
                if depth > sc.map[row + dx] + sc.bias {
                    shadowed += 1;
                }
            }
        }
        shadowed
    }
    let half = sc.pcf as i32 / 2;
    let inside = matches!(sc.pcf, 3 | 5)
        && su >= half
        && sv >= half
        && su < sc.width as i32 - half
        && sv < sc.height as i32 - half;
    let (shadowed, count) = match sc.pcf {
        1 => (interior::<1>(sc, su, sv, frag_depth), 1),
        3 if inside => (interior::<3>(sc, su, sv, frag_depth), 9),
        5 if inside => (interior::<5>(sc, su, sv, frag_depth), 25),
        _ => {
            let mut shadowed = 0i32;
            let mut count = 0i32;
            for dy in -half..=half {
                for dx in -half..=half {
                    let tx = (su + dx).clamp(0, sc.width as i32 - 1) as usize;
                    let ty = (sv + dy).clamp(0, sc.height as i32 - 1) as usize;
                    let sd = sc.map[ty * sc.width as usize + tx];
                    if frag_depth > sd + sc.bias {
                        shadowed += 1;
                    }
                    count += 1;
                }
            }
            (shadowed, count)
        }
    };
    let factor = shadowed as f32 / count.max(1) as f32;
    1.0 - factor * sc.darkness
}

/// Rasterize every triangle into `band`.
#[allow(clippy::too_many_arguments)]
pub fn rasterize_band(
    band: &mut [Pixel],
    y0: u32,
    width: u32,
    tris: &[SetupTri],
    materials: &[&Material],
    lights: &[Light],
    cam_pos: Vec3,
    cull_backfaces: bool,
    mode: RenderMode,
    shadow: Option<&ShadowCtx>,
) {
    rasterize_band_with_mips(
        band,
        y0,
        width,
        tris,
        materials,
        lights,
        cam_pos,
        cull_backfaces,
        mode,
        shadow,
        &[],
        false,
        &[],
    )
}

/// Internal path: per-material cached chains; empty slice is the old path.
#[allow(clippy::too_many_arguments)]
pub(crate) fn rasterize_band_with_mips(
    band: &mut [Pixel],
    y0: u32,
    width: u32,
    tris: &[SetupTri],
    materials: &[&Material],
    lights: &[Light],
    cam_pos: Vec3,
    cull_backfaces: bool,
    mode: RenderMode,
    shadow: Option<&ShadowCtx>,
    mip_chains: &[Option<&[nova3d_core::texture::Texture]>],
    anisotropic: bool,
    per_light: &[(usize, ShadowCtx<'_>)],
) {
    let width_f = width as f32;
    let band_rows = band.len() / width as usize;
    let y_lo = y0 as f32;
    let y_hi = (y0 + band_rows as u32) as f32 - 1.0;
    let row_w = width as usize;
    let eps = -1e-6f32;

    for tri in tris {
        let v0 = tri.v[0];
        let v1 = tri.v[1];
        let v2 = tri.v[2];
        let area = edge(v0.sx, v0.sy, v1.sx, v1.sy, v2.sx, v2.sy);
        if area.abs() < 1e-8 {
            continue;
        }
        if cull_backfaces && area > 0.0 {
            continue;
        }
        let inv_area = 1.0 / area;

        let minx = v0.sx.min(v1.sx).min(v2.sx);
        let maxx = v0.sx.max(v1.sx).max(v2.sx);
        let miny = v0.sy.min(v1.sy).min(v2.sy);
        let maxy = v0.sy.max(v1.sy).max(v2.sy);
        let xmin = minx.floor().max(0.0) as i32;
        let xmax = maxx.ceil().min(width_f - 1.0) as i32;
        let ymin = miny.floor().max(y_lo) as i32;
        let ymax = maxy.ceil().min(y_hi) as i32;
        if xmax < xmin || ymax < ymin {
            continue;
        }

        let step_x0 = v1.sy - v2.sy;
        let step_x1 = v2.sy - v0.sy;
        let step_x2 = v0.sy - v1.sy;
        let step_y0 = v2.sx - v1.sx;
        let step_y1 = v0.sx - v2.sx;
        let step_y2 = v1.sx - v0.sx;
        let material = materials[tri.material];
        let mip_chain = mip_chains.get(tri.material).and_then(|m| *m);
        let flat = tri.flat_normal;

        for y in ymin..=ymax {
            let py = y as f32 + 0.5;
            let px0 = xmin as f32 + 0.5;
            let mut w0 = edge(v1.sx, v1.sy, v2.sx, v2.sy, px0, py);
            let mut w1 = edge(v2.sx, v2.sy, v0.sx, v0.sy, px0, py);
            let mut w2 = edge(v0.sx, v0.sy, v1.sx, v1.sy, px0, py);
            let row_base = ((y - y0 as i32) as usize) * row_w;

            for x in xmin..=xmax {
                let b0 = w0 * inv_area;
                let b1 = w1 * inv_area;
                let b2 = w2 * inv_area;

                if b0 >= eps && b1 >= eps && b2 >= eps {
                    // Use an anchored affine plane. The weights accumulated in
                    // f32 need not sum to exactly one; multiplying all three by
                    // an identical depth creates false differences between
                    // coplanar fragments and visible z-fighting. Anchoring also
                    // guarantees exact constant depth without a depth epsilon,
                    // so genuinely closer surfaces still win.
                    let depth = v0.depth + b1 * (v1.depth - v0.depth) + b2 * (v2.depth - v0.depth);
                    let idx = row_base + x as usize;
                    if depth < band[idx].depth {
                        let inv_w = b0 * v0.inv_w + b1 * v1.inv_w + b2 * v2.inv_w;
                        let inv = 1.0 / inv_w;

                        let color = match mode {
                            RenderMode::Depth => Color::gray((1.0 - depth).clamp(0.0, 1.0)),
                            RenderMode::Normals => {
                                let n = (v0.normal * (b0 * v0.inv_w)
                                    + v1.normal * (b1 * v1.inv_w)
                                    + v2.normal * (b2 * v2.inv_w))
                                    * inv;
                                let n = n.normalize();
                                Color::rgb(n.x * 0.5 + 0.5, n.y * 0.5 + 0.5, n.z * 0.5 + 0.5)
                            }
                            RenderMode::Shaded => {
                                let uv = (v0.uv * (b0 * v0.inv_w)
                                    + v1.uv * (b1 * v1.inv_w)
                                    + v2.uv * (b2 * v2.inv_w))
                                    * inv;
                                let texel = match (material.diffuse_texture.as_ref(), mip_chain) {
                                    (Some(texture), Some(levels)) if !levels.is_empty() => {
                                        // GPU implicit derivatives use 2x2 pixel quads. Extrapolate
                                        // perspective-correct UV to the neighbouring helper lane;
                                        // this also works along clipped triangle boundaries.
                                        let eval = |delta: f32, e0: f32, e1: f32, e2: f32| {
                                            let a = b0 + delta * e0 * inv_area;
                                            let b = b1 + delta * e1 * inv_area;
                                            let c = b2 + delta * e2 * inv_area;
                                            let denom = a * v0.inv_w + b * v1.inv_w + c * v2.inv_w;
                                            if denom.abs() < 1e-12 {
                                                return uv;
                                            }
                                            (v0.uv * (a * v0.inv_w)
                                                + v1.uv * (b * v1.inv_w)
                                                + v2.uv * (c * v2.inv_w))
                                                * (1.0 / denom)
                                        };
                                        let sx = if x & 1 == 0 { 1.0 } else { -1.0 };
                                        let sy = if y & 1 == 0 { 1.0 } else { -1.0 };
                                        let dx = (eval(sx, step_x0, step_x1, step_x2) - uv) * sx;
                                        let dy = (eval(sy, step_y0, step_y1, step_y2) - uv) * sy;
                                        let tw = texture.width() as f32;
                                        let th = texture.height() as f32;
                                        let rho_x =
                                            ((dx.x * tw).powi(2) + (dx.y * th).powi(2)).sqrt();
                                        let rho_y =
                                            ((dy.x * tw).powi(2) + (dy.y * th).powi(2)).sqrt();
                                        let rho = rho_x.max(rho_y);
                                        let lod = if rho.is_finite() && rho > 0.0 {
                                            rho.log2()
                                        } else {
                                            0.0
                                        };
                                        if anisotropic
                                            && rho.is_finite()
                                            && rho > 1.0
                                            && rho > rho_x.min(rho_y) * 1.25
                                        {
                                            let (major_uv, minor) = if rho_x >= rho_y {
                                                (dx, rho_y)
                                            } else {
                                                (dy, rho_x)
                                            };
                                            let filtered_lod =
                                                minor.max(rho * 0.25).max(1.0).log2();
                                            let mut total = Color::new(0.0, 0.0, 0.0, 0.0);
                                            for offset in [-0.375, -0.125, 0.125, 0.375] {
                                                let at = uv + major_uv * offset;
                                                total += texture.sample_mip(
                                                    levels,
                                                    at.x,
                                                    at.y,
                                                    material.filter,
                                                    filtered_lod,
                                                ) * 0.25;
                                            }
                                            total
                                        } else {
                                            texture.sample_mip(
                                                levels,
                                                uv.x,
                                                uv.y,
                                                material.filter,
                                                lod,
                                            )
                                        }
                                    }
                                    _ => material.texture_sample(uv),
                                };
                                // Gouraud without shadows only needs UV and vertex color.
                                // Avoid position interpolation and normalization per pixel.
                                let needs_position = shadow.is_some()
                                    || !per_light.is_empty()
                                    || tri.shade_mode != ShadeMode::Gouraud;
                                let world_pos = if needs_position {
                                    (v0.world_pos * (b0 * v0.inv_w)
                                        + v1.world_pos * (b1 * v1.inv_w)
                                        + v2.world_pos * (b2 * v2.inv_w))
                                        * inv
                                } else {
                                    Vec3::ZERO
                                };
                                let view_dir = if !per_light.is_empty()
                                    || tri.shade_mode != ShadeMode::Gouraud
                                {
                                    (cam_pos - world_pos).normalize()
                                } else {
                                    Vec3::ZERO
                                };

                                // Inline shadow factor — uses exact interpolated world_pos.
                                let sh = match shadow {
                                    Some(sc) => shadow_factor(sc, world_pos),
                                    None => 1.0,
                                };

                                let shade_mode = if !per_light.is_empty()
                                    && tri.shade_mode == ShadeMode::Gouraud
                                {
                                    ShadeMode::Phong
                                } else {
                                    tri.shade_mode
                                };
                                let shade = |normal| {
                                    if per_light.is_empty() {
                                        shade_lighting(
                                            normal,
                                            world_pos,
                                            view_dir,
                                            material,
                                            material.albedo * texel,
                                            lights,
                                        )
                                    } else {
                                        shade_lighting_with_visibility(
                                            normal,
                                            world_pos,
                                            view_dir,
                                            material,
                                            material.albedo * texel,
                                            lights,
                                            |i| {
                                                per_light
                                                    .iter()
                                                    .find(|(index, _)| *index == i)
                                                    .map_or(1.0, |(_, ctx)| {
                                                        shadow_factor(ctx, world_pos)
                                                    })
                                            },
                                        )
                                    }
                                };
                                let lit = match shade_mode {
                                    ShadeMode::Phong => {
                                        let n = (v0.normal * (b0 * v0.inv_w)
                                            + v1.normal * (b1 * v1.inv_w)
                                            + v2.normal * (b2 * v2.inv_w))
                                            * inv;
                                        shade(n.normalize())
                                    }
                                    ShadeMode::Flat => shade(flat),
                                    ShadeMode::Gouraud => {
                                        let vc = (v0.color * (b0 * v0.inv_w)
                                            + v1.color * (b1 * v1.inv_w)
                                            + v2.color * (b2 * v2.inv_w))
                                            * inv;
                                        vc * texel
                                    }
                                };

                                if sh < 1.0 {
                                    // Legacy approximation: dim the combined lighting, retaining a 30% floor.
                                    Color::new(
                                        lit.r * sh + lit.r * (1.0 - sh) * 0.3,
                                        lit.g * sh + lit.g * (1.0 - sh) * 0.3,
                                        lit.b * sh + lit.b * (1.0 - sh) * 0.3,
                                        lit.a,
                                    )
                                } else {
                                    lit
                                }
                            }
                        };
                        band[idx].color = color.clamp().to_rgba_bytes();
                        band[idx].depth = depth;
                    }
                }
                w0 += step_x0;
                w1 += step_x1;
                w2 += step_x2;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Test espejo del shader WGSL de sombras (gpu_backend.rs, fase M7-95).
//
// `shadow_factor_wgsl_mirror` es una traducción LÍNEA A LÍNEA del WGSL que
// corre en la GPU (función `shadow_factor` del shader). Si ambos producen el
// mismo resultado que `shadow_factor` (el CPU de referencia), la traducción
// es correcta. Este test corre SIEMPRE (sin feature gpu) para que cualquier
// cambio en el CPU obligue a revisar el espejo y el WGSL.
// ---------------------------------------------------------------------------
#[cfg(test)]
mod wgsl_shadow_mirror_tests {
    use super::*;

    /// Traducción del WGSL de gpu_backend.rs — NO copiar de shadow_factor:
    /// se mantiene fiel al texto del shader (params en el orden bias/darkness/
    /// pcf/map_w, flip de Y en sv, casts i32, clamp del PCF, fórmula final).
    fn shadow_factor_wgsl_mirror(sc: &ShadowCtx, world_pos: Vec3) -> f32 {
        // let clip = u.shadow_light_vp * vec4<f32>(world_pos, 1.0);
        let clip = sc.light_vp.transform_vec4(Vec4::from_vec3(world_pos, 1.0));
        // if (clip.w <= 0.0) { return 1.0; }
        if clip.w <= 0.0 {
            return 1.0;
        }
        // let iw = 1.0 / clip.w; ndc_x/y/z; frag_depth = ndc_z*0.5+0.5
        let iw = 1.0 / clip.w;
        let ndc_x = clip.x * iw;
        let ndc_y = clip.y * iw;
        let ndc_z = clip.z * iw;
        let frag_depth = ndc_z * 0.5 + 0.5;

        // bounds-check NDC (fix del "cuadrado gigante")
        if ndc_x < -1.0 || ndc_x > 1.0 || ndc_y < -1.0 || ndc_y > 1.0 || ndc_z < -1.0 || ndc_z > 1.0
        {
            return 1.0;
        }

        // let su/sv — NOTA el flip de Y en sv, igual que el WGSL.
        let map_w = sc.width as i32;
        let map_h = sc.height as i32;
        let su = ((ndc_x * 0.5 + 0.5) * sc.width as f32) as i32;
        let sv = ((1.0 - (ndc_y * 0.5 + 0.5)) * sc.height as f32) as i32;

        if su < 0 || sv < 0 || su >= map_w || sv >= map_h {
            return 1.0;
        }

        // PCF con clamp en los bordes.
        let half = sc.pcf as i32 / 2;
        let mut shadowed: i32 = 0;
        let mut count: i32 = 0;
        for dy in -half..=half {
            for dx in -half..=half {
                let tx = (su + dx).clamp(0, map_w - 1) as usize;
                let ty = (sv + dy).clamp(0, map_h - 1) as usize;
                let sd = sc.map[ty * sc.width as usize + tx];
                if frag_depth > sd + sc.bias {
                    shadowed += 1;
                }
                count += 1;
            }
        }
        let factor = shadowed as f32 / count.max(1) as f32;
        1.0 - factor * sc.darkness
    }

    /// ShadowCtx sintético determinista: VP ortográfica simple + mapa con
    /// profundidades variadas (incluye 1.0 = "cielo" y un escalón central).
    fn synthetic_ctx() -> ShadowCtx<'static> {
        let w = 16u32;
        let h = 12u32;
        let mut map = vec![1.0f32; (w * h) as usize];
        for y in 0..h {
            for x in 0..w {
                // Un "bloque" de geometría en el centro del mapa.
                if (4..=9).contains(&x) && (3..=7).contains(&y) {
                    map[(y * w + x) as usize] = 0.42;
                }
            }
        }
        // Ortográfica unitaria: x→x, y→y, z∈[-1,1] remapeado como el motor.
        let vp = Mat4::orthographic(-1.0, 1.0, -1.0, 1.0, 1.0, 10.0);
        ShadowCtx {
            map: Box::leak(map.into_boxed_slice()),
            width: w,
            height: h,
            light_vp: vp,
            bias: 0.008,
            pcf: 3,
            darkness: 0.45,
        }
    }

    #[test]
    fn specialized_pcf_matches_reference_interior_edges_and_fallback() {
        let mut seed = 0x12345678u32;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed
        };
        for (width, height) in [(1, 1), (2, 2), (3, 5), (16, 12), (31, 17)] {
            let map: Vec<f32> = (0..width * height)
                .map(|_| (next() % 1000) as f32 / 1000.)
                .collect();
            for pcf in [0, 1, 2, 3, 5, 7] {
                let sc = ShadowCtx {
                    map: &map,
                    width,
                    height,
                    light_vp: Mat4::identity(),
                    bias: 0.004,
                    pcf,
                    darkness: 0.83,
                };
                let border = [-1.00001, -1.0, -0.999999, 0., 0.999999, 1.0, 1.00001];
                for x in border {
                    for y in border {
                        let p = Vec3::new(x, y, 0.1);
                        assert_eq!(
                            shadow_factor(&sc, p).to_bits(),
                            shadow_factor_wgsl_mirror(&sc, p).to_bits(),
                            "{width}x{height} pcf={pcf} p={p:?}"
                        );
                    }
                }
                for _ in 0..5000 {
                    let x = (next() % 240000) as f32 / 100000. - 1.2;
                    let y = (next() % 240000) as f32 / 100000. - 1.2;
                    let z = (next() % 240000) as f32 / 100000. - 1.2;
                    let p = Vec3::new(x, y, z);
                    assert_eq!(
                        shadow_factor(&sc, p).to_bits(),
                        shadow_factor_wgsl_mirror(&sc, p).to_bits(),
                        "{width}x{height} pcf={pcf} p={p:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn wgsl_shadow_mirror_matches_cpu() {
        let sc = synthetic_ctx();
        // Puntos dentro del mapa, en el bloque, fuera del frustum, detrás de
        // la luz y justo en los bordes — el espejo debe clavar el resultado.
        let samples = [
            (0.0, 0.0, -2.0), // centro del mapa (dentro del bloque)
            (0.5, 0.4, -3.0), // bloque, más lejos de la luz
            (0.9, 0.8, -1.2), // borde del mapa
            (-0.99, -0.99, -9.0),
            (2.0, 0.0, -2.0),  // fuera del frustum → 1.0
            (0.0, 0.0, 1.0),   // detrás/antes del near → depende del clip.w
            (0.0, 0.0, -20.0), // más allá del far → fuera
            (0.2, -0.2, -5.0), // fuera del bloque pero dentro del mapa
        ];
        for &(x, y, z) in &samples {
            let p = Vec3::new(x, y, z);
            let cpu = shadow_factor(&sc, p);
            let mirror = shadow_factor_wgsl_mirror(&sc, p);
            assert_eq!(
                cpu, mirror,
                "WGSL mirror diverge del CPU en {p:?}: cpu={cpu} mirror={mirror}"
            );
        }
    }
}
