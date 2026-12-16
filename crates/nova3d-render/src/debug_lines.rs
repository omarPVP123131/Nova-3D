//! Debug line renderer (roadmap M2-33): draw 3D line segments into a framebuffer
//! (wireframe, gizmos, bounding boxes). Bresenham in screen space after projection.

use nova3d_scene::camera::Camera;
use crate::framebuffer::Framebuffer;
use nova3d_math::{Mat4, Vec3, Vec4};

/// A list of colored 3D line segments to overlay.
#[derive(Clone, Debug, Default)]
pub struct DebugLines {
    pub segments: Vec<(Vec3, Vec3, [u8; 4])>,
}

impl DebugLines {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn line(&mut self, a: Vec3, b: Vec3, color: [u8; 4]) -> &mut Self {
        self.segments.push((a, b, color));
        self
    }
}

/// Project a world point to screen pixel coords, or `None` if behind the camera.
pub fn project(vp: &Mat4, p: Vec3, width: f32, height: f32) -> Option<(i32, i32)> {
    let clip = vp.transform_vec4(Vec4::from_vec3(p, 1.0));
    if clip.w <= 1e-6 {
        return None;
    }
    let iw = 1.0 / clip.w;
    let ndcx = clip.x * iw;
    let ndcy = clip.y * iw;
    let sx = (ndcx * 0.5 + 0.5) * width;
    let sy = (1.0 - (ndcy * 0.5 + 0.5)) * height;
    Some((sx as i32, sy as i32))
}

/// Bresenham line between two pixel coords, clipped to the framebuffer.
pub fn draw_line(fb: &mut Framebuffer, x0: i32, y0: i32, x1: i32, y1: i32, color: [u8; 4]) {
    let w = fb.width as i32;
    let h = fb.height as i32;
    let (mut x0, mut y0) = (x0, y0);
    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    loop {
        if (0..w).contains(&x0) && (0..h).contains(&y0) {
            fb.pixels[(y0 as u32 * fb.width + x0 as u32) as usize].color = color;
        }
        if x0 == x1 && y0 == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        if e2 <= dx {
            err += dx;
            y0 += sy;
        }
    }
}

/// Draw every segment of `lines` (only segments with both endpoints in front).
pub fn render(fb: &mut Framebuffer, lines: &DebugLines, camera: &Camera) {
    let vp = camera.view_projection();
    let wf = fb.width as f32;
    let hf = fb.height as f32;
    for (a, b, color) in &lines.segments {
        if let (Some(pa), Some(pb)) = (project(&vp, *a, wf, hf), project(&vp, *b, wf, hf)) {
            draw_line(fb, pa.0, pa.1, pb.0, pb.1, *color);
        }
    }
}
