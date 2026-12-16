//! Per-fragment Blinn-Phong lighting evaluation, shared by the Phong, Flat and
//! Gouraud shading paths.

use nova3d_core::color::Color;
use nova3d_core::material::Material;
use nova3d_math::Vec3;
use nova3d_scene::light::Light;

/// Evaluate direct lighting for a single fragment.
///
/// - `normal`    — surface normal (will be normalized).
/// - `world_pos` — fragment position in world space.
/// - `view_dir`  — unit vector from the surface toward the camera.
/// - `base`      — already-textured diffuse color of the material at this point.
pub fn shade_lighting(
    normal: Vec3,
    world_pos: Vec3,
    view_dir: Vec3,
    material: &Material,
    base: Color,
    lights: &[Light],
) -> Color {
    shade_lighting_with_visibility(normal, world_pos, view_dir, material, base, lights, |_| 1.0)
}

/// Light-specific attenuation before summing and clamping. Ambient should
/// always receive visibility 1; validated callers only target direct lights.
pub(crate) fn shade_lighting_with_visibility(
    normal: Vec3,
    world_pos: Vec3,
    view_dir: Vec3,
    material: &Material,
    base: Color,
    lights: &[Light],
    visibility: impl Fn(usize) -> f32,
) -> Color {
    let n = normal.normalize();
    let v = view_dir.normalize();
    let mut out = Color::BLACK;

    for (i, light) in lights.iter().enumerate() {
        let weight = visibility(i);
        match light {
            Light::Ambient { color, intensity } => {
                out += *color * (*intensity * weight) * base;
            }
            Light::Directional {
                direction,
                color,
                intensity,
            } => {
                // `direction` is the way light travels; L points toward the light.
                let l = (-*direction).normalize();
                let ndotl = n.dot(l);
                if ndotl <= 0.0 {
                    continue;
                }
                out += base * (*color) * (*intensity * weight) * ndotl;
                add_specular(
                    &mut out,
                    n,
                    l,
                    v,
                    material,
                    *color,
                    *intensity * weight,
                    1.0,
                );
            }
            Light::Point {
                position,
                color,
                intensity,
                range,
            } => {
                let to_l = *position - world_pos;
                let dist = to_l.length();
                if dist < 1e-6 {
                    continue;
                }
                let l = to_l * (1.0 / dist);
                let ndotl = n.dot(l);
                if ndotl <= 0.0 {
                    continue;
                }
                // Smooth quadratic-ish attenuation.
                let atten = 1.0 / (1.0 + (dist / *range).powi(2));
                out += base * (*color) * (*intensity * weight) * ndotl * atten;
                add_specular(
                    &mut out,
                    n,
                    l,
                    v,
                    material,
                    *color,
                    *intensity * weight,
                    atten,
                );
            }
            Light::Spot {
                position,
                direction,
                color,
                intensity,
                range,
                inner_angle,
                outer_angle,
            } => {
                let to_l = *position - world_pos;
                let dist = to_l.length();
                if dist < 1e-6 {
                    continue;
                }
                let l = to_l * (1.0 / dist);
                let ndotl = n.dot(l);
                if ndotl <= 0.0 {
                    continue;
                }
                // Atenuación de cono: cos del ángulo entre el rayo y el eje.
                // `direction` apunta hacia la escena, así que el rayo saliente
                // es -direction.
                let cos_a = l.dot(-*direction);
                let cos_inner = inner_angle.cos();
                let cos_outer = outer_angle.cos();
                if cos_a <= cos_outer {
                    continue; // fuera del cono
                }
                let cone = if cos_a >= cos_inner {
                    1.0
                } else {
                    (cos_a - cos_outer) / (cos_inner - cos_outer)
                };
                let atten = (1.0 / (1.0 + (dist / *range).powi(2))) * cone;
                out += base * (*color) * (*intensity * weight) * ndotl * atten;
                add_specular(
                    &mut out,
                    n,
                    l,
                    v,
                    material,
                    *color,
                    *intensity * weight,
                    atten,
                );
            }
        }
    }
    out.clamp()
}

#[inline]
#[allow(clippy::too_many_arguments)]
fn add_specular(
    out: &mut Color,
    n: Vec3,
    l: Vec3,
    v: Vec3,
    material: &Material,
    color: Color,
    intensity: f32,
    atten: f32,
) {
    if material.shininess <= 0.0 {
        return;
    }
    let h = (l + v).normalize();
    let ndoth = n.dot(h);
    if ndoth > 0.0 {
        let spec = ndoth.powf(material.shininess);
        *out += color * intensity * material.specular * spec * atten;
    }
}

// ---- PBR: Cook-Torrance microfacet BRDF (roadmap M3-43) -----------------

/// GGX (Trowbridge-Reitz) normal distribution.
pub fn distribution_ggx(n: Vec3, h: Vec3, roughness: f32) -> f32 {
    let a = roughness * roughness;
    let a2 = a * a;
    let ndoth = n.dot(h).max(0.0);
    let d = ndoth * ndoth * (a2 - 1.0) + 1.0;
    a2 / (std::f32::consts::PI * d * d + 1e-7)
}

/// Schlick-GGX geometry (Smith).
pub fn geometry_smith(n: Vec3, v: Vec3, roughness: f32) -> f32 {
    let k = (roughness + 1.0).powi(2) / 8.0;
    let ndotv = n.dot(v).max(0.0);
    ndotv / (ndotv * (1.0 - k) + k + 1e-7)
}

/// Fresnel-Schlick.
pub fn fresnel_schlick(cos: f32, f0: Color) -> Color {
    let f = (1.0 - cos).powf(5.0);
    Color::rgb(
        f0.r + (1.0 - f0.r) * f,
        f0.g + (1.0 - f0.g) * f,
        f0.b + (1.0 - f0.b) * f,
    )
}

/// Cook-Torrance specular response for one light direction.
pub fn cook_torrance(n: Vec3, v: Vec3, l: Vec3, roughness: f32, f0: Color) -> Color {
    let h = (v + l).normalize();
    let ndotl = n.dot(l).max(0.0);
    let ndotv = n.dot(v).max(0.0);
    let d = distribution_ggx(n, h, roughness);
    let g = geometry_smith(n, v, roughness) * geometry_smith(n, l, roughness);
    let f = fresnel_schlick(h.dot(v).max(0.0), f0);
    let denom = (4.0 * ndotv * ndotl).max(1e-7);
    let spec = (d * g) / denom;
    Color::rgb(f.r * spec * ndotl, f.g * spec * ndotl, f.b * spec * ndotl)
}

#[cfg(test)]
mod spot_tests {
    use super::*;
    use nova3d_core::material::Material;
    use nova3d_scene::light::Light;

    #[test]
    fn spot_ilumina_dentro_y_no_fuera_del_cono() {
        let mat = Material::default();
        let base = Color::rgb(1.0, 1.0, 1.0);
        // Spot a 4 de altura apuntando hacia abajo; conos 10°→25°.
        let light = Light::spot(
            Vec3::new(0.0, 4.0, 0.0),
            Vec3::new(0.0, -1.0, 0.0),
            Color::WHITE,
            2.0,
            12.0,
            10f32.to_radians(),
            25f32.to_radians(),
        );
        // Punto justo debajo (eje del cono): iluminado.
        let dentro = shade_lighting(
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            &mat,
            base,
            [light.clone()].as_slice(),
        );
        // Punto a 3 lateral: ángulo atan(3/3) = 45° > 25° → fuera del cono.
        let fuera = shade_lighting(
            Vec3::new(3.0, 1.0, 0.0),
            Vec3::new(3.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            &mat,
            base,
            &[light],
        );
        assert!(dentro.r > 0.3, "dentro del cono debe iluminar: {dentro:?}");
        assert!(
            fuera.r < 0.01,
            "fuera del cono debe quedar oscuro: {fuera:?}"
        );
    }

    #[test]
    fn spot_atenua_con_la_distancia() {
        let mat = Material::default();
        let base = Color::rgb(1.0, 1.0, 1.0);
        let light = Light::spot(
            Vec3::new(0.0, 4.0, 0.0),
            Vec3::new(0.0, -1.0, 0.0),
            Color::WHITE,
            2.0,
            4.0,
            20f32.to_radians(),
            40f32.to_radians(),
        );
        let cerca = shade_lighting(
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            &mat,
            base,
            [light.clone()].as_slice(),
        );
        // Mucho más lejos pero aún en el eje: rango 4 → atenúa fuerte.
        let lejos = shade_lighting(
            Vec3::new(0.0, -6.0, 0.0),
            Vec3::new(0.0, -7.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            &mat,
            base,
            &[light],
        );
        assert!(
            cerca.r > lejos.r,
            "más cerca debe iluminar más: {cerca:?} vs {lejos:?}"
        );
    }
}

#[cfg(test)]
mod pbr_tests {
    use super::*;

    #[test]
    fn pbr_front_vs_back() {
        let n = Vec3::new(0.0, 1.0, 0.0);
        let v = Vec3::new(0.0, 1.0, 0.0);
        let front = cook_torrance(
            n,
            v,
            Vec3::new(0.0, 1.0, 0.0),
            0.4,
            Color::rgb(0.04, 0.04, 0.04),
        );
        let back = cook_torrance(
            n,
            v,
            Vec3::new(0.0, -1.0, 0.0),
            0.4,
            Color::rgb(0.04, 0.04, 0.04),
        );
        assert!(front.luminance() >= back.luminance());
    }
}
