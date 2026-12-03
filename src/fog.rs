//! Linear axial-distance fog shared by the CPU and GPU rendering paths.
//! Depth is distance along the camera forward axis, not radial distance.
use crate::{Camera, Color, Framebuffer};
use rayon::prelude::*;

/// Fog affects geometry only, not the cleared background. Distances use world
/// units along the camera's forward axis. Disabled by default.
#[derive(Clone, Copy, Debug)]
pub struct FogSettings {
    pub enabled: bool,
    pub color: Color,
    pub start: f32,
    pub end: f32,
    /// Maximum blend factor, clamped to 0..1.
    pub opacity: f32,
}
impl Default for FogSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            color: Color::BLACK,
            start: 0.0,
            end: 1.0,
            opacity: 1.0,
        }
    }
}
impl FogSettings {
    /// Invalid/non-finite inputs or camera near/far disable fog in both paths.
    pub fn validated(self, camera: &Camera) -> Option<Self> {
        if !self.enabled
            || !self.start.is_finite()
            || !self.end.is_finite()
            || self.start < 0.0
            || self.end <= self.start
            || !(self.end - self.start).is_finite()
            || !self.opacity.is_finite()
            || ![self.color.r, self.color.g, self.color.b]
                .iter()
                .all(|x| x.is_finite())
            || !camera.near.is_finite()
            || !camera.far.is_finite()
            || camera.near <= 0.0
            || camera.far <= camera.near
            || !(camera.far - camera.near).is_finite()
            || !(camera.far * camera.near).is_finite()
        {
            return None;
        }
        Some(Self {
            opacity: self.opacity.clamp(0.0, 1.0),
            color: self.color.clamp(),
            ..self
        })
    }
}

/// Convert window depth [0,1] to positive view-axis distance. Depth=1 is the
/// far plane; background detection must be done separately by the caller.
pub fn view_distance(depth: f32, camera: &Camera) -> f32 {
    if camera.ortho.is_some() {
        camera.near + depth * (camera.far - camera.near)
    } else {
        camera.near * camera.far / (camera.far - depth * (camera.far - camera.near))
    }
}

/// Apply after the geometry render and before retro color quantization. Depth
/// and alpha are untouched. Must not be used with the GPU's placeholder depth.
pub fn apply_fog(frame: &mut Framebuffer, camera: &Camera, fog: FogSettings) {
    let Some(fog) = fog.validated(camera) else {
        return;
    };
    let rgb = [fog.color.r, fog.color.g, fog.color.b];
    let apply = |p: &mut crate::framebuffer::Pixel| {
        if !p.depth.is_finite() || p.depth >= 1.0 || p.depth < 0.0 {
            return;
        }
        let d = view_distance(p.depth, camera);
        let factor = ((d - fog.start) / (fog.end - fog.start)).clamp(0.0, 1.0) * fog.opacity;
        for (c, v) in rgb.iter().enumerate() {
            let base = p.color[c] as f32 / 255.0;
            p.color[c] = ((base + (v - base) * factor).clamp(0.0, 1.0) * 255.0).round() as u8;
        }
    };
    // Disjoint pixel chunks are independent. Avoid scheduling for small frames
    // and single-worker pools; arithmetic and depth/alpha behavior are unchanged.
    if frame.pixels.len() >= 65_536 && rayon::current_num_threads() > 1 {
        frame.pixels.par_chunks_mut(4096).for_each(|chunk| {
            for p in chunk {
                apply(p);
            }
        });
    } else {
        for p in &mut frame.pixels {
            apply(p);
        }
    }
}
