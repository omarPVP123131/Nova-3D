//! Backend abstraction (roadmap M7-91): decouples *what* renders a scene from
//! the rest of the engine. Today there is a single backend — the software CPU
//! rasterizer. The trait is the seam where a wgpu/GPU backend will plug in
//! later without touching gameplay code.

use crate::framebuffer::Framebuffer;
use nova3d_scene::camera::Camera;
use nova3d_scene::scene::Scene;

/// What to write into each covered fragment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderMode {
    /// Fully shaded (Blinn-Phong). The default.
    Shaded,
    /// Grayscale depth buffer, near = bright. Classic debug view.
    Depth,
    /// World-space normals encoded as RGB. Reveals smoothing/normal issues.
    Normals,
}

/// A rendering backend. Implementations own their configuration and produce a
/// [`Framebuffer`] for a given scene/camera.
pub trait Backend: Send + Sync {
    fn render_scene(&self, scene: &Scene, camera: &Camera) -> Framebuffer;
    fn name(&self) -> &'static str;
}
