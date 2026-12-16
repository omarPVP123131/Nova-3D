//! Alpha blending (roadmap M2-24): composite a source framebuffer onto a
//! destination using the over operator with per-pixel alpha.

use nova3d_render::framebuffer::Framebuffer;

/// Blend `src` over `dst` in-place using the over operator (pre-multiplied
/// alpha assumed from the source's alpha channel).
pub fn blend_over(dst: &mut Framebuffer, src: &Framebuffer) {
    let n = dst.pixels.len().min(src.pixels.len());
    for i in 0..n {
        let sa = src.pixels[i].color[3] as f32 / 255.0;
        for c in 0..3 {
            let s = src.pixels[i].color[c] as f32;
            let d = dst.pixels[i].color[c] as f32;
            dst.pixels[i].color[c] = (s * sa + d * (1.0 - sa)).round() as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Color;

    #[test]
    fn opaque_source_overwrites() {
        let mut dst = Framebuffer::new(1, 1);
        dst.clear(Color::rgb(0.2, 0.2, 0.2));
        let mut src = Framebuffer::new(1, 1);
        src.clear(Color::rgb(1.0, 0.0, 0.0)); // fully opaque
        blend_over(&mut dst, &src);
        assert_eq!(dst.pixels[0].color[0], 255);
    }

    #[test]
    fn half_alpha_blends() {
        let mut dst = Framebuffer::new(1, 1);
        dst.clear(Color::rgb(0.0, 0.0, 0.0));
        let mut src = Framebuffer::new(1, 1);
        src.pixels[0].color = [255, 255, 255, 128]; // ~50% alpha
        blend_over(&mut dst, &src);
        let v = dst.pixels[0].color[0];
        assert!(
            v > 100 && v < 200,
            "half-alpha should blend to ~128, got {v}"
        );
    }
}
