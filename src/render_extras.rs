#![allow(clippy::all)]
//! Render extras: depth pre-pass (M2-26), stencil buffer (M2-27),
//! SSAO (M4-60), motion blur (M4-62), parallax mapping (M3-45).

use crate::framebuffer::Framebuffer;
use nova3d_math::Vec2;

// ---- Depth pre-pass concept (M2-26) ----

/// Returns true if a depth pre-pass is worthwhile (enough objects to benefit
/// from early-z rejection).
pub fn should_depth_prepass(object_count: usize) -> bool {
    object_count > 20
}

// ---- Stencil buffer (M2-27) ----

#[derive(Clone, Debug, Default)]
pub struct StencilBuffer {
    pub data: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

impl StencilBuffer {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            data: vec![0; (width * height) as usize],
            width,
            height,
        }
    }
    pub fn write(&mut self, x: u32, y: u32, value: u8) {
        if let Some(p) = self.data.get_mut((y * self.width + x) as usize) {
            *p = value;
        }
    }
    pub fn test(&self, x: u32, y: u32, mask: u8) -> bool {
        self.data
            .get((y * self.width + x) as usize)
            .map(|&v| v & mask != 0)
            .unwrap_or(false)
    }
    pub fn clear(&mut self) {
        self.data.fill(0);
    }
}

// ---- SSAO approximation (M4-60) ----

/// Screen-space ambient occlusion: darken pixels whose neighbours have large
/// depth variance (concave corners). Approximation using depth-only.
pub fn ssao(fb: &mut Framebuffer, radius: u32, intensity: f32) {
    let w = fb.width as i32;
    let h = fb.height as i32;
    let r = radius as i32;
    let mut occlusion = vec![0.0f32; fb.pixels.len()];
    for y in 0..h {
        for x in 0..w {
            let idx = (y as u32 * fb.width + x as u32) as usize;
            let center_depth = fb.pixels[idx].depth;
            if center_depth >= 1.0 {
                continue;
            }
            let mut var = 0.0;
            let mut count = 0;
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    let nx = x + dx;
                    let ny = y + dy;
                    if nx < 0 || ny < 0 || nx >= w || ny >= h {
                        continue;
                    }
                    let nd = fb.pixels[(ny as u32 * fb.width + nx as u32) as usize].depth;
                    var += (nd - center_depth).abs();
                    count += 1;
                }
            }
            if count > 0 {
                occlusion[idx] = (var / count as f32 * intensity).clamp(0.0, 0.8);
            }
        }
    }
    for (i, o) in occlusion.iter().enumerate() {
        let dim = 1.0 - o;
        for c in 0..3 {
            fb.pixels[i].color[c] = (fb.pixels[i].color[c] as f32 * dim) as u8;
        }
    }
}

// ---- Motion blur (M4-62) ----

/// Cheap depth-based motion blur: blur far pixels more than near.
pub fn motion_blur(fb: &mut Framebuffer, strength: f32) {
    let w = fb.width as usize;
    let h = fb.height as usize;
    let original: Vec<[u8; 4]> = fb.pixels.iter().map(|p| p.color).collect();
    for y in 0..h {
        for x in 0..w {
            let idx = y * w + x;
            let depth = fb.pixels[idx].depth;
            if depth >= 1.0 {
                continue;
            }
            let blur = (depth * strength).min(5.0) as i32;
            if blur == 0 {
                continue;
            }
            let mut acc = [0u32; 3];
            let mut n = 0u32;
            for dx in -blur..=blur {
                let nx = (x as i32 + dx).clamp(0, w as i32 - 1) as usize;
                let s = &original[y * w + nx];
                for c in 0..3 {
                    acc[c] += s[c] as u32;
                }
                n += 1;
            }
            for c in 0..3 {
                fb.pixels[idx].color[c] = (acc[c] / n) as u8;
            }
        }
    }
}

// ---- Parallax mapping (M3-45) ----

/// Offset UV coordinates based on a height value and view direction (tangent space).
pub fn parallax_uv(uv: Vec2, view_dir: Vec2, height: f32, scale: f32) -> Vec2 {
    uv - view_dir * (height * scale)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn depth_prepass_threshold() {
        assert!(!should_depth_prepass(5));
        assert!(should_depth_prepass(50));
    }

    #[test]
    fn stencil_write_read() {
        let mut s = StencilBuffer::new(4, 4);
        s.write(1, 1, 0xFF);
        assert!(s.test(1, 1, 1));
        assert!(!s.test(0, 0, 1));
        s.clear();
        assert!(!s.test(1, 1, 1));
    }

    #[test]
    fn ssao_changes_image() {
        let mut fb = Framebuffer::new(8, 8);
        for (i, p) in fb.pixels.iter_mut().enumerate() {
            p.depth = if i % 2 == 0 { 0.5 } else { 0.9 };
            p.color = [200, 200, 200, 255];
        }
        let before = fb.hash();
        ssao(&mut fb, 1, 10.0);
        assert_ne!(fb.hash(), before);
    }

    #[test]
    fn motion_blur_runs() {
        let mut fb = Framebuffer::new(8, 2);
        for p in &mut fb.pixels {
            p.depth = 0.5;
            p.color = [100, 50, 50, 255];
        }
        motion_blur(&mut fb, 3.0);
        assert_eq!(fb.width, 8);
    }

    #[test]
    fn parallax_offsets_uv() {
        let uv = Vec2::new(0.5, 0.5);
        let view = Vec2::new(0.0, -1.0);
        let result = parallax_uv(uv, view, 0.5, 0.1);
        assert!((result.y - 0.55).abs() < 1e-4);
    }
}
