//! Shadow mapping (roadmap M4-53, M4-55, M4-56): directional shadows via a
//! light-space depth pass + postprocess shadow factor with PCF softening.

use crate::framebuffer::Framebuffer;
use nova3d_math::{Mat4, Vec4};

/// Reconstruct the world-space position of a pixel from camera depth + inverse VP.
fn reconstruct_world_pos(inv_vp: &Mat4, ndc_x: f32, ndc_y: f32, depth: f32) -> nova3d_math::Vec3 {
    let ndc_z = depth * 2.0 - 1.0;
    let clip = inv_vp.transform_vec4(Vec4::new(ndc_x, ndc_y, ndc_z, 1.0));
    clip.persp_div()
}

/// Apply directional shadows as a postprocess.
///
/// - `shadow_depth`: light-space depth values (same layout as Framebuffer.depth).
/// - `shadow_w/h`: shadow map dimensions.
/// - `light_vp`: view-projection matrix used for the shadow pass.
/// - `cam_inv_vp`: inverse of the camera's view-projection.
/// - `bias`: depth bias to avoid self-shadowing acne (M4-56).
/// - `pcf_samples`: PCF kernel size (1 = hard, 3 = 3×3 soft) (M4-55).
/// - `darkness`: how much to darken shadowed pixels (0..1, 0.5 = half brightness).
#[allow(clippy::too_many_arguments)]
pub fn apply_shadows(
    fb: &mut Framebuffer,
    shadow_depth: &[f32],
    shadow_w: u32,
    shadow_h: u32,
    light_vp: &Mat4,
    cam_inv_vp: &Mat4,
    bias: f32,
    pcf_samples: u32,
    darkness: f32,
) {
    let wf = fb.width as f32;
    let hf = fb.height as f32;

    for y in 0..fb.height {
        for x in 0..fb.width {
            let idx = (y * fb.width + x) as usize;
            let pixel_depth = fb.pixels[idx].depth;
            if pixel_depth >= 1.0 {
                continue; // background
            }

            let ndc_x = 2.0 * (x as f32 + 0.5) / wf - 1.0;
            let ndc_y = 1.0 - 2.0 * (y as f32 + 0.5) / hf;
            let world = reconstruct_world_pos(cam_inv_vp, ndc_x, ndc_y, pixel_depth);

            let light_clip = light_vp.transform_vec4(Vec4::from_vec3(world, 1.0));
            if light_clip.w <= 0.0 {
                continue;
            }
            let iw = 1.0 / light_clip.w;
            let lndc_x = light_clip.x * iw;
            let lndc_y = light_clip.y * iw;
            let lndc_z = light_clip.z * iw;
            let frag_depth = lndc_z * 0.5 + 0.5;

            let su = ((lndc_x * 0.5 + 0.5) * shadow_w as f32) as i32;
            let sv = ((1.0 - (lndc_y * 0.5 + 0.5)) * shadow_h as f32) as i32;
            if su < 0 || sv < 0 || su >= shadow_w as i32 || sv >= shadow_h as i32 {
                continue;
            }

            // PCF: sample neighbourhood and average.
            let mut shadowed = 0;
            let mut count = 0;
            let half = pcf_samples as i32 / 2;
            for dy in -half..=half {
                for dx in -half..=half {
                    let tx = (su + dx).clamp(0, shadow_w as i32 - 1) as usize;
                    let ty = (sv + dy).clamp(0, shadow_h as i32 - 1) as usize;
                    let sd = shadow_depth[ty * shadow_w as usize + tx];
                    if frag_depth > sd + bias {
                        shadowed += 1;
                    }
                    count += 1;
                }
            }
            let factor = shadowed as f32 / count.max(1) as f32;
            if factor > 0.0 {
                let dim = 1.0 - factor * darkness;
                for c in 0..3 {
                    fb.pixels[idx].color[c] = (fb.pixels[idx].color[c] as f32 * dim) as u8;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nova3d_math::Vec3;
    use nova3d_core::primitives;
    use crate::{Camera, Material, Object, Renderer, Scene, Transform};

    #[test]
    fn shadows_darken_some_pixels() {
        let mut scene = Scene::new();
        scene.background = crate::Color::rgb(0.5, 0.5, 0.5);
        scene.add_object(
            Object::new(
                primitives::plane(20.0, 20.0, 1, 1),
                Material::matte(crate::Color::WHITE),
            )
            .with_transform(&Transform::default()),
        );
        scene.add_object(
            Object::new(primitives::cube(2.0), Material::matte(crate::Color::RED))
                .with_transform(&Transform::at(Vec3::new(0.0, 3.0, 0.0))),
        );
        scene.add_light(crate::Light::directional(
            Vec3::new(0.3, -1.0, 0.2),
            crate::Color::WHITE,
            1.0,
        ));

        let cam = Camera::new(Vec3::new(4.0, 4.0, 6.0), Vec3::ZERO, 1.0, 4.0 / 3.0);
        let mut light_cam = Camera::new(Vec3::new(-1.5, 5.0, -1.0), Vec3::ZERO, 1.0, 1.0);
        light_cam.up = Vec3::new(0.0, 0.0, 1.0);
        let renderer = Renderer::new(128, 96);

        let shadow_fb = renderer.render(&scene, &light_cam);
        let shadow_depth: Vec<f32> = shadow_fb.pixels.iter().map(|p| p.depth).collect();
        let light_vp = light_cam.view_projection();
        let cam_inv_vp = cam.view_projection().invert().unwrap();

        let mut fb = renderer.render(&scene, &cam);
        let before: Vec<[u8; 4]> = fb.pixels.iter().map(|p| p.color).collect();

        apply_shadows(
            &mut fb,
            &shadow_depth,
            128,
            96,
            &light_vp,
            &cam_inv_vp,
            0.005,
            1,
            0.5,
        );

        let changed = fb
            .pixels
            .iter()
            .zip(before.iter())
            .filter(|(p, b)| p.color != **b)
            .count();
        assert!(
            changed > 0,
            "shadows must darken at least some pixels, changed={changed}"
        );
    }
}
