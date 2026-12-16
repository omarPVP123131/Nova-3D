//! Post-processing passes that operate on a finished framebuffer (roadmap
//! M4-58 fog, M4-63 color grading). They read the per-pixel depth, so no
//! rasterizer changes are needed and the base render is untouched.

use nova3d_core::color::Color;
use crate::framebuffer::Framebuffer;

/// Exponential distance fog: blend every pixel toward `fog_color` based on its
/// depth (near = unchanged, far = fog color).
pub fn fog(fb: &mut Framebuffer, fog_color: Color, density: f32) {
    let fog = fog_color.clamp();
    for p in &mut fb.pixels {
        let factor = (1.0 - (-density * p.depth.max(0.0)).exp()).clamp(0.0, 1.0);
        let cur = Color::from_bytes(p.color[0], p.color[1], p.color[2], p.color[3]);
        let out = cur.lerp(fog, factor);
        p.color = out.to_rgba_bytes();
    }
}

/// Per-channel color grading via 256-entry lookup tables (curves / LUT).
pub fn color_grade(fb: &mut Framebuffer, lut_r: &[u8; 256], lut_g: &[u8; 256], lut_b: &[u8; 256]) {
    for p in &mut fb.pixels {
        p.color[0] = lut_r[p.color[0] as usize];
        p.color[1] = lut_g[p.color[1] as usize];
        p.color[2] = lut_b[p.color[2] as usize];
    }
}

/// Build an identity LUT.
pub fn identity_lut() -> [u8; 256] {
    let mut l = [0u8; 256];
    let mut i = 0;
    while i < 256 {
        l[i] = i as u8;
        i += 1;
    }
    l
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Color;

    #[test]
    fn fog_blends_far_pixels() {
        let mut fb = Framebuffer::new(2, 1);
        fb.pixels[0].color = [100, 100, 100, 255];
        fb.pixels[0].depth = 0.0; // near
        fb.pixels[1].color = [100, 100, 100, 255];
        fb.pixels[1].depth = 1.0; // far
        fog(&mut fb, Color::WHITE, 4.0);
        // near pixel unchanged, far pixel pushed toward white
        assert_eq!(fb.pixels[0].color, [100, 100, 100, 255]);
        assert!(
            fb.pixels[1].color[0] > 100,
            "far pixel must fog toward white"
        );
    }

    #[test]
    fn identity_lut_preserves_image() {
        let mut fb = Framebuffer::new(1, 1);
        fb.pixels[0].color = [10, 20, 30, 255];
        let id = identity_lut();
        let before = fb.pixels[0].color;
        color_grade(&mut fb, &id, &id, &id);
        assert_eq!(fb.pixels[0].color, before);
    }
}

/// Bloom: bright pixels are isolated, box-blurred and added back (roadmap M4-59).
#[allow(clippy::needless_range_loop)]
pub fn bloom(fb: &mut Framebuffer, threshold: f32, intensity: f32) {
    let w = fb.width as usize;
    let h = fb.height as usize;
    let mut bright = vec![[0u32; 4]; w * h];
    for (i, p) in fb.pixels.iter().enumerate() {
        let lum =
            (0.299 * p.color[0] as f32 + 0.587 * p.color[1] as f32 + 0.114 * p.color[2] as f32)
                / 255.0;
        if lum > threshold {
            let s = ((lum - threshold) / (1.0 - threshold).max(1e-3)).clamp(0.0, 1.0);
            bright[i] = [
                (p.color[0] as f32 * s) as u32,
                (p.color[1] as f32 * s) as u32,
                (p.color[2] as f32 * s) as u32,
                255,
            ];
        }
    }
    // One-pass 3x3 box blur.
    let mut blurred = vec![[0u32; 4]; w * h];
    for y in 0..h {
        for x in 0..w {
            let mut acc = [0u32; 4];
            let mut n = 0u32;
            for dy in -1..=1_i32 {
                for dx in -1..=1_i32 {
                    let nx = (x as i32 + dx).clamp(0, w as i32 - 1) as usize;
                    let ny = (y as i32 + dy).clamp(0, h as i32 - 1) as usize;
                    let b = bright[ny * w + nx];
                    for c in 0..3 {
                        acc[c] += b[c];
                    }
                    n += 1;
                }
            }
            for c in 0..3 {
                acc[c] /= n;
            }
            blurred[y * w + x] = acc;
        }
    }
    for (i, p) in fb.pixels.iter_mut().enumerate() {
        for c in 0..3 {
            let v = p.color[c] as f32 + blurred[i][c] as f32 * intensity;
            p.color[c] = v.clamp(0.0, 255.0) as u8;
        }
    }
}

/// Vignette: darken pixels by their squared distance from the center (M4-64).
pub fn vignette(fb: &mut Framebuffer, strength: f32) {
    let w = fb.width as f32;
    let h = fb.height as f32;
    for y in 0..fb.height {
        for x in 0..fb.width {
            let dx = x as f32 / w * 2.0 - 1.0;
            let dy = y as f32 / h * 2.0 - 1.0;
            let f = (1.0 - strength * (dx * dx + dy * dy)).max(0.0);
            let p = &mut fb.pixels[(y * fb.width + x) as usize];
            for c in 0..3 {
                p.color[c] = (p.color[c] as f32 * f).clamp(0.0, 255.0) as u8;
            }
        }
    }
}

#[cfg(test)]
mod postprocess_extra_tests {
    use super::*;

    #[test]
    fn vignette_darkens_corners_more_than_center() {
        let mut fb = Framebuffer::new(4, 4);
        for p in &mut fb.pixels {
            p.color = [200, 200, 200, 255];
        }
        vignette(&mut fb, 0.6);
        let center = fb.pixels[(4 + 1) as usize].color[0];
        let corner = fb.pixels[0].color[0];
        assert!(corner < center, "corner must be darker than center");
    }

    #[test]
    fn bloom_runs() {
        let mut fb = Framebuffer::new(2, 1);
        fb.pixels[0].color = [255, 255, 255, 255];
        fb.pixels[1].color = [10, 10, 10, 255];
        bloom(&mut fb, 0.7, 0.5);
        assert_eq!(fb.width, 2);
    }
}
