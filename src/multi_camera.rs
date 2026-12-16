//! Multiple cameras / viewports (roadmap M2-32): render several camera views
//! into sub-regions of a single output framebuffer.

use crate::Renderer;
use nova3d_render::framebuffer::Framebuffer;
use nova3d_scene::camera::Camera;
use nova3d_scene::scene::Scene;

/// A sub-viewport: camera + destination rect (x, y, width, height) in the output.
pub struct Viewport {
    pub camera: Camera,
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// Render every viewport into a single framebuffer.
pub fn render_multi(renderer: &Renderer, scene: &Scene, viewports: &[Viewport]) -> Framebuffer {
    let mut out = Framebuffer::new(renderer.width, renderer.height);
    out.clear(crate::Color::BLACK);
    for vp in viewports {
        let sub = Renderer::new(vp.width, vp.height).render(scene, &vp.camera);
        for y in 0..vp.height.min(out.height - vp.y) {
            for x in 0..vp.width.min(out.width - vp.x) {
                let si = (y * vp.width + x) as usize;
                let oi = ((vp.y + y) * out.width + (vp.x + x)) as usize;
                out.pixels[oi] = sub.pixels[si];
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::showcase::showcase_scene;

    #[test]
    fn two_viewports_fill_output() {
        let (scene, _) = showcase_scene(4.0 / 3.0);
        let cam_a = Camera::new(
            nova3d_math::Vec3::new(0.0, 2.0, 8.0),
            nova3d_math::Vec3::ZERO,
            1.0,
            1.0,
        );
        let cam_b = Camera::new(
            nova3d_math::Vec3::new(5.0, 2.0, 0.0),
            nova3d_math::Vec3::ZERO,
            1.0,
            1.0,
        );
        let vps = [
            Viewport {
                camera: cam_a,
                x: 0,
                y: 0,
                width: 32,
                height: 24,
            },
            Viewport {
                camera: cam_b,
                x: 32,
                y: 0,
                width: 32,
                height: 24,
            },
        ];
        let r = Renderer::new(64, 24);
        let fb = render_multi(&r, &scene, &vps);
        assert_eq!(fb.width, 64);
        assert_eq!(fb.height, 24);
    }
}
