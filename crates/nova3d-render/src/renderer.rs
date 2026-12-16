//! The renderer: runs the whole pipeline and writes a [`Framebuffer`].

use crate::backend::{Backend, RenderMode};
use crate::clip::{clip_triangle, triangle_fully_inside, ClipVertex};
use crate::framebuffer::Framebuffer;
use crate::rasterizer::{project, rasterize_band_with_mips, SetupTri, ShadowCtx};
use crate::shader::shade_lighting;
use nova3d_core::color::Color;
use nova3d_core::material::{Material, ShadeMode};
use nova3d_math::{Vec3, Vec4};
use nova3d_scene::camera::Camera;
use nova3d_scene::scene::Scene;
use rayon::prelude::*;

/// The reference software (CPU) backend.
pub struct SoftwareBackend {
    pub width: u32,
    pub height: u32,
    pub band_height: u32,
    pub cull_backfaces: bool,
    pub cull_frustum: bool,
    pub msaa: u32,
    pub mode: RenderMode,
    /// Optional shadow map data for inline shadow mapping.
    pub shadow_map: Option<Vec<f32>>,
    pub shadow_width: u32,
    pub shadow_height: u32,
    pub shadow_vp: Option<nova3d_math::Mat4>,
    pub shadow_bias: f32,
    pub shadow_pcf: u32,
    pub shadow_darkness: f32,
    /// Cull front faces in shadow pass (renders back faces) to avoid self-shadowing.
    pub shadow_cull_front: bool,
}

impl SoftwareBackend {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            band_height: 32,
            cull_backfaces: false,
            cull_frustum: true,
            msaa: 1,
            mode: RenderMode::Shaded,
            shadow_map: None,
            shadow_width: 0,
            shadow_height: 0,
            shadow_vp: None,
            shadow_bias: 0.003,
            shadow_pcf: 3,
            shadow_darkness: 0.4,
            shadow_cull_front: true,
        }
    }
    /// Render with shared retro settings (color pass runs after rasterization).
    /// For MSAA, the existing CPU snap grid is in supersampled pixels.
    pub fn render_scene_with_retro(
        &self,
        scene: &Scene,
        camera: &Camera,
        settings: crate::retro_style::RetroSettings,
    ) -> Framebuffer {
        let settings = settings.normalized();
        let mut frame = self.render_scene_with_snap_impl(
            scene,
            camera,
            settings.vertex_snap,
            true,
            crate::fog::FogSettings::default(),
            false,
            false,
            &[],
        );
        crate::retro_style::apply_color_settings(&mut frame, settings);
        frame
    }
    /// Shared fog and retro effects. Fog is applied per sample before CPU MSAA
    /// resolve and before retro color quantization; GPU currently uses 1 sample.
    pub fn render_scene_with_effects(
        &self,
        scene: &Scene,
        camera: &Camera,
        settings: crate::retro_style::RetroSettings,
        fog: crate::fog::FogSettings,
    ) -> Framebuffer {
        let settings = settings.normalized();
        let mut frame = self.render_scene_with_snap_impl(
            scene,
            camera,
            settings.vertex_snap,
            true,
            fog,
            false,
            false,
            &[],
        );
        crate::retro_style::apply_color_settings(&mut frame, settings);
        frame
    }
    /// Render shared effects with explicit texture settings. Mipmaps are opt-in;
    /// the default path and all existing render APIs continue to use level zero.
    /// With MSAA, LOD is evaluated at the supersampled internal resolution.
    pub fn render_scene_with_texture_settings(
        &self,
        scene: &Scene,
        camera: &Camera,
        settings: crate::retro_style::RetroSettings,
        fog: crate::fog::FogSettings,
        textures: nova3d_core::texture::TextureSettings,
    ) -> Framebuffer {
        let settings = settings.normalized();
        let mut frame = self.render_scene_with_snap_impl(
            scene,
            camera,
            settings.vertex_snap,
            true,
            fog,
            textures.mipmaps,
            false,
            &[],
        );
        crate::retro_style::apply_color_settings(&mut frame, settings);
        frame
    }
    /// Explicit texture quality. Anisotropic 4x requires mipmaps and is opt-in.
    pub fn render_scene_with_texture_quality(
        &self,
        scene: &Scene,
        camera: &Camera,
        settings: crate::retro_style::RetroSettings,
        fog: crate::fog::FogSettings,
        quality: nova3d_core::texture::TextureQuality,
    ) -> Framebuffer {
        let settings = settings.normalized();
        let mut frame = self.render_scene_with_snap_impl(
            scene,
            camera,
            settings.vertex_snap,
            true,
            fog,
            quality.mipmaps,
            quality.mipmaps && quality.anisotropic_4x,
            &[],
        );
        crate::retro_style::apply_color_settings(&mut frame, settings);
        frame
    }
    /// Render up to two validated, independently assigned direct-light maps.
    /// When nonempty these override legacy combined-light shadows. Gouraud
    /// switches to per-fragment Phong for this mode.
    pub fn render_scene_with_light_shadows(
        &self,
        scene: &Scene,
        camera: &Camera,
        settings: crate::retro_style::RetroSettings,
        fog: crate::fog::FogSettings,
        quality: nova3d_core::texture::TextureQuality,
        shadows: &[crate::light_shadows::LightShadow],
    ) -> Result<Framebuffer, &'static str> {
        crate::light_shadows::validate(scene, shadows)?;
        let settings = settings.normalized();
        let mut frame = self.render_scene_with_snap_impl(
            scene,
            camera,
            settings.vertex_snap,
            true,
            fog,
            quality.mipmaps,
            quality.mipmaps && quality.anisotropic_4x,
            shadows,
        );
        crate::retro_style::apply_color_settings(&mut frame, settings);
        Ok(frame)
    }
    /// Render with optional screen-space vertex snapping, in internal pixels.
    /// Values outside 0.01–64 pixels (or non-finite) disable snapping. This is an artistic effect,
    /// not accurate PS1 emulation; it may create visible seams and jitter.
    pub fn render_scene_with_vertex_snap(
        &self,
        scene: &Scene,
        camera: &Camera,
        snap: f32,
    ) -> Framebuffer {
        self.render_scene_with_snap_impl(
            scene,
            camera,
            snap,
            false,
            crate::fog::FogSettings::default(),
            false,
            false,
            &[],
        )
    }
    // The shared settings API snaps before clipping to match the GPU vertex
    // stage. The old public method keeps its original after-clipping behavior.
    #[allow(clippy::too_many_arguments)] // pipeline hot path; the 9 params are the render contract
    fn render_scene_with_snap_impl(
        &self,
        scene: &Scene,
        camera: &Camera,
        snap: f32,
        before_clip: bool,
        fog: crate::fog::FogSettings,
        mipmaps: bool,
        anisotropic: bool,
        light_shadows: &[crate::light_shadows::LightShadow],
    ) -> Framebuffer {
        let snap = if snap.is_finite() && (0.01..=64.0).contains(&snap) {
            snap
        } else {
            0.0
        };
        let scale = self.msaa.max(1);
        let iw = self.width * scale;
        let ih = self.height * scale;
        let mut fb = Framebuffer::new_cleared(iw, ih, scene.background);

        let wf = iw as f32;
        let hf = ih as f32;
        let proj = |cv: &ClipVertex| {
            let mut vertex = project(cv, wf, hf);
            if snap > 0.0 && !before_clip {
                vertex.sx = (vertex.sx / snap).round() * snap;
                vertex.sy = (vertex.sy / snap).round() * snap;
            }
            vertex
        };
        // Match the GPU vertex stage's screen grid and preserve clip z/w.
        let snap_clip = |mut cv: ClipVertex, bias: f32| {
            // OpenGL clip space uses [-w,w]; two clip units correspond to one
            // normalized depth unit. Depth-only passes exclude camera bias.
            if bias != 0.0 {
                cv.clip.z += 2.0 * bias * cv.clip.w;
            }
            if before_clip && snap > 0.0 && cv.clip.w > 0.000001 {
                let w = cv.clip.w;
                let sx = (cv.clip.x / w * 0.5 + 0.5) * wf;
                let sy = (0.5 - cv.clip.y / w * 0.5) * hf;
                let px = (sx / snap).round() * snap;
                let py = (sy / snap).round() * snap;
                cv.clip.x = (px / wf * 2.0 - 1.0) * w;
                cv.clip.y = (1.0 - py / hf * 2.0) * w;
            }
            cv
        };
        let vp = camera.projection().mul_mat(&camera.view());
        let cam_pos = camera.position;
        let lights = &scene.lights;

        // El buffer de triángulos se dimensiona de una vez: crecer por
        // realojo duplicando un buffer de varios MB por frame cuesta
        // memcpy repetido. El conteo es un pase barato; el recorte puede
        // dividir triángulos (+12,5 % de margen) y el frustum culling
        // hace que sobrar capacidad sea inofensivo.
        let total_tris: usize = scene.objects.iter().map(|o| o.mesh.triangle_count()).sum();
        let mut setup: Vec<SetupTri> = Vec::with_capacity(total_tris + total_tris / 8);
        let mut materials: Vec<&Material> = Vec::with_capacity(scene.objects.len());
        // Scratch del vertex stage deduplicado (se reutilizan las
        // capacidades entre objetos dentro de la misma pasada).
        let mut wp_cache: Vec<Vec3> = Vec::new();
        let mut wn_cache: Vec<Vec3> = Vec::new();
        let mut clip_cache: Vec<Vec4> = Vec::new();
        let mut gcol_cache: Vec<Color> = Vec::new();

        for obj in &scene.objects {
            let model = obj.transform;
            if self.cull_frustum {
                let (bmin, bmax) = crate::culling::mesh_aabb_world(&obj.mesh, &model);
                if crate::culling::is_outside_frustum(&vp, bmin, bmax) {
                    continue;
                }
            }
            let mat_idx = materials.len();
            materials.push(&obj.material);
            let normal_mat = model.normal_matrix();
            let shade_mode = obj.material.shade_mode;
            // The depth-only renderer is used for shadow maps; camera overlay
            // offsets must never alter those maps or their cache contract.
            let depth_bias = if self.mode == RenderMode::Depth {
                0.0
            } else {
                obj.material.normalized_depth_bias()
            };

            // Vertex stage con deduplicación: en mallas indexadas el mismo
            // vértice comparte muchos triángulos, y su posición de mundo,
            // normal, coordenadas de clip y (en Gouraud) su color sombreado
            // son funciones puras del índice — se calculan una vez por
            // objeto cuando hay compartición y por esquina cuando no
            // (sopa de triángulos). Mismas funciones con mismos inputs:
            // resultados bit-idénticos; solo se elimina trabajo repetido.
            let n_verts = obj.mesh.vertices.len();
            let shared = n_verts < obj.mesh.triangle_count().saturating_mul(3);
            let gouraud = shade_mode == ShadeMode::Gouraud;
            if shared {
                wp_cache.clear();
                wn_cache.clear();
                clip_cache.clear();
                gcol_cache.clear();
                wp_cache.resize(n_verts, Vec3::ZERO);
                wn_cache.resize(n_verts, Vec3::ZERO);
                clip_cache.resize(n_verts, Vec4::ZERO);
                gcol_cache.resize(n_verts, Color::WHITE);
                for (vi, v) in obj.mesh.vertices.iter().enumerate() {
                    let wp = model.transform_point(v.position);
                    let wn = normal_mat.transform_dir(v.normal).normalize();
                    wp_cache[vi] = wp;
                    wn_cache[vi] = wn;
                    clip_cache[vi] = vp.transform_vec4(Vec4::from_vec3(wp, 1.0));
                    if gouraud {
                        gcol_cache[vi] = shade_lighting(
                            wn,
                            wp,
                            (cam_pos - wp).normalize(),
                            &obj.material,
                            obj.material.albedo,
                            lights,
                        );
                    }
                }
            }
            // Valores por esquina con o sin caché, con la misma matemática.
            let corner = |i: u32, v: &nova3d_core::mesh::Vertex| -> (Vec3, Vec3, Vec4, Color) {
                if shared {
                    (
                        wp_cache[i as usize],
                        wn_cache[i as usize],
                        clip_cache[i as usize],
                        gcol_cache[i as usize],
                    )
                } else {
                    let wp = model.transform_point(v.position);
                    let wn = normal_mat.transform_dir(v.normal).normalize();
                    let clip = vp.transform_vec4(Vec4::from_vec3(wp, 1.0));
                    let color = if gouraud {
                        shade_lighting(
                            wn,
                            wp,
                            (cam_pos - wp).normalize(),
                            &obj.material,
                            obj.material.albedo,
                            lights,
                        )
                    } else {
                        Color::WHITE
                    };
                    (wp, wn, clip, color)
                }
            };

            for (i0, i1, i2) in obj.mesh.triangles() {
                let v0 = &obj.mesh.vertices[i0 as usize];
                let v1 = &obj.mesh.vertices[i1 as usize];
                let v2 = &obj.mesh.vertices[i2 as usize];

                let (wp0, wn0, clip0, color0) = corner(i0, v0);
                let (wp1, wn1, clip1, color1) = corner(i1, v1);
                let (wp2, wn2, clip2, color2) = corner(i2, v2);

                let flat_normal = (wp1 - wp0).cross(wp2 - wp0).normalize();

                let cv0 = snap_clip(
                    ClipVertex {
                        clip: clip0,
                        world_pos: wp0,
                        normal: wn0,
                        uv: v0.uv,
                        color: color0,
                    },
                    depth_bias,
                );
                let cv1 = snap_clip(
                    ClipVertex {
                        clip: clip1,
                        world_pos: wp1,
                        normal: wn1,
                        uv: v1.uv,
                        color: color1,
                    },
                    depth_bias,
                );
                let cv2 = snap_clip(
                    ClipVertex {
                        clip: clip2,
                        world_pos: wp2,
                        normal: wn2,
                        uv: v2.uv,
                        color: color2,
                    },
                    depth_bias,
                );

                if triangle_fully_inside(&cv0, &cv1, &cv2) {
                    // Clipping would return these three vertices unchanged.
                    setup.push(SetupTri {
                        v: [proj(&cv0), proj(&cv1), proj(&cv2)],
                        material: mat_idx,
                        flat_normal,
                        shade_mode,
                    });
                } else {
                    let polygon = clip_triangle(cv0, cv1, cv2);
                    if polygon.len() < 3 {
                        continue;
                    }
                    let p0 = proj(&polygon[0]);
                    for k in 1..polygon.len() - 1 {
                        let pa = proj(&polygon[k]);
                        let pb = proj(&polygon[k + 1]);
                        setup.push(SetupTri {
                            v: [p0, pa, pb],
                            material: mat_idx,
                            flat_normal,
                            shade_mode,
                        });
                    }
                }
            }
        }

        // Build shadow context if available.
        let sc = match (&self.shadow_map, &self.shadow_vp) {
            (Some(map), Some(lvp)) => Some(ShadowCtx {
                map: map.as_slice(),
                width: self.shadow_width,
                height: self.shadow_height,
                light_vp: *lvp,
                bias: self.shadow_bias,
                pcf: self.shadow_pcf,
                darkness: self.shadow_darkness,
            }),
            _ => None,
        };

        let per_light: Vec<(usize, ShadowCtx<'_>)> = light_shadows
            .iter()
            .map(|s| {
                (
                    s.light_index,
                    ShadowCtx {
                        map: &s.depth,
                        width: s.width,
                        height: s.height,
                        light_vp: s.light_vp,
                        bias: s.bias,
                        pcf: s.pcf,
                        darkness: s.darkness,
                    },
                )
            })
            .collect();

        let mip_chains: Vec<Option<&[nova3d_core::texture::Texture]>> =
            if mipmaps && self.mode == RenderMode::Shaded {
                materials
                    .iter()
                    .map(|m| m.diffuse_texture.as_ref().map(|t| t.cached_mipmaps()))
                    .collect()
            } else {
                Vec::new()
            };

        let chunk = (iw * self.band_height) as usize;
        let mode = self.mode;
        let sc_ref = if per_light.is_empty() {
            sc.as_ref()
        } else {
            None
        };
        fb.pixels
            .par_chunks_mut(chunk)
            .enumerate()
            .for_each(|(band_index, band)| {
                let y0 = band_index as u32 * self.band_height;
                rasterize_band_with_mips(
                    band,
                    y0,
                    iw,
                    &setup,
                    &materials,
                    lights,
                    cam_pos,
                    self.cull_backfaces,
                    mode,
                    sc_ref,
                    &mip_chains,
                    anisotropic,
                    &per_light,
                );
            });

        crate::fog::apply_fog(&mut fb, camera, fog);
        if scale <= 1 {
            return fb;
        }
        let s = scale as usize;
        let mut out = Framebuffer::new(self.width, self.height);
        out.clear(scene.background);
        for y in 0..self.height as usize {
            for x in 0..self.width as usize {
                let mut acc = [0u32; 4];
                for dy in 0..s {
                    for dx in 0..s {
                        let c = fb.pixels[(y * s + dy) * iw as usize + (x * s + dx)].color;
                        acc[0] += c[0] as u32;
                        acc[1] += c[1] as u32;
                        acc[2] += c[2] as u32;
                        acc[3] += c[3] as u32;
                    }
                }
                let n = (s * s) as u32;
                out.pixels[y * self.width as usize + x].color = [
                    (acc[0] / n) as u8,
                    (acc[1] / n) as u8,
                    (acc[2] / n) as u8,
                    (acc[3] / n) as u8,
                ];
            }
        }
        out
    }
}

impl Backend for SoftwareBackend {
    fn name(&self) -> &'static str {
        "software"
    }
    fn render_scene(&self, scene: &Scene, camera: &Camera) -> Framebuffer {
        self.render_scene_with_vertex_snap(scene, camera, 0.0)
    }
}

/// Public entry point.
pub struct Renderer {
    pub width: u32,
    pub height: u32,
    backend: Box<dyn Backend>,
}

impl Renderer {
    pub fn new(width: u32, height: u32) -> Self {
        Self::with_backend(width, height, Box::new(SoftwareBackend::new(width, height)))
    }

    pub fn with_mode(width: u32, height: u32, mode: RenderMode) -> Self {
        let backend = SoftwareBackend {
            mode,
            ..SoftwareBackend::new(width, height)
        };
        Self::with_backend(width, height, Box::new(backend))
    }

    pub fn with_backend(width: u32, height: u32, backend: Box<dyn Backend>) -> Self {
        Self {
            width,
            height,
            backend,
        }
    }

    pub fn render(&self, scene: &Scene, camera: &Camera) -> Framebuffer {
        self.backend.render_scene(scene, camera)
    }

    pub fn backend_name(&self) -> &'static str {
        self.backend.name()
    }
}
