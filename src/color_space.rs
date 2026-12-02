//! Color spaces + tonemapping (roadmap M1-21): linear↔sRGB conversion and an
//! ACES filmic tonemap applied as a postprocess.

use crate::framebuffer::Framebuffer;

/// Linear → sRGB encode (per channel).
pub fn linear_to_srgb(c: f32) -> f32 {
    if c <= 0.003_130_8 {
        12.92 * c
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

/// sRGB → linear decode (per channel).
pub fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.040_45 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// ACES filmic approximation, clamped to `[0, 1]`.
pub fn aces_filmic(x: f32) -> f32 {
    let a = 2.51;
    let b = 0.03;
    let c = 2.43;
    let d = 0.59;
    let e = 0.14;
    ((x * (a * x + b)) / (x * (c * x + d) + e)).clamp(0.0, 1.0)
}

/// Apply ACES tonemap + sRGB encode to every pixel.
pub fn tonemap_aces(fb: &mut Framebuffer) {
    for p in &mut fb.pixels {
        let r = aces_filmic(p.color[0] as f32 / 255.0);
        let g = aces_filmic(p.color[1] as f32 / 255.0);
        let b = aces_filmic(p.color[2] as f32 / 255.0);
        p.color[0] = (linear_to_srgb(r) * 255.0).round() as u8;
        p.color[1] = (linear_to_srgb(g) * 255.0).round() as u8;
        p.color[2] = (linear_to_srgb(b) * 255.0).round() as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn srgb_round_trips() {
        for v in [0.0, 0.25, 0.5, 0.8, 1.0] {
            let back = srgb_to_linear(linear_to_srgb(v));
            assert!((back - v).abs() < 1e-3, "round trip failed at {v}");
        }
    }

    #[test]
    fn aces_is_in_range_and_monotonic() {
        assert!((aces_filmic(0.0)).abs() < 1e-3);
        assert!(aces_filmic(1.0) > aces_filmic(0.0));
        assert!(aces_filmic(5.0) <= 1.0);
    }

    #[test]
    fn tonemap_keeps_dimensions() {
        let mut fb = Framebuffer::new(2, 2);
        tonemap_aces(&mut fb);
        assert_eq!(fb.width, 2);
        assert_eq!(fb.height, 2);
    }
}
