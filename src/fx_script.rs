//! FX scripting (roadmap M9-134): trigger post-process effects from script commands.

use nova3d_render::framebuffer::Framebuffer;

/// Apply a named post-process effect to `fb`.
/// Supported: `"bloom"`, `"vignette"`, `"fog"`, `"tonemap"`, `"grayscale"`.
pub fn apply_fx(fb: &mut Framebuffer, name: &str) {
    match name {
        "bloom" => nova3d_render::postprocess::bloom(fb, 0.7, 0.5),
        "vignette" => nova3d_render::postprocess::vignette(fb, 0.5),
        "fog" => nova3d_render::postprocess::fog(fb, crate::Color::rgb(0.5, 0.6, 0.7), 3.0),
        "tonemap" => nova3d_render::color_space::tonemap_aces(fb),
        "grayscale" => {
            for p in &mut fb.pixels {
                let lum = (0.299 * p.color[0] as f32
                    + 0.587 * p.color[1] as f32
                    + 0.114 * p.color[2] as f32) as u8;
                p.color[0] = lum;
                p.color[1] = lum;
                p.color[2] = lum;
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Color;

    #[test]
    fn vignette_changes_frame() {
        let mut fb = Framebuffer::new(8, 8);
        fb.clear(Color::rgb(0.8, 0.8, 0.8));
        let before = fb.hash();
        apply_fx(&mut fb, "vignette");
        assert_ne!(fb.hash(), before, "vignette must change the frame");
    }

    #[test]
    fn unknown_fx_is_noop() {
        let mut fb = Framebuffer::new(2, 2);
        fb.clear(Color::WHITE);
        let before = fb.hash();
        apply_fx(&mut fb, "nonexistent");
        assert_eq!(fb.hash(), before);
    }
}
