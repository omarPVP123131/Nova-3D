//! Render-to-texture (roadmap M2-29): convert a framebuffer into a sampleable
//! [`Texture`] so post-process chains and world-space UI can re-use rendered
//! content.

use crate::framebuffer::Framebuffer;
use nova3d_core::texture::Texture;

/// Extract the color buffer of `fb` as a `Texture`.
pub fn framebuffer_to_texture(fb: &Framebuffer) -> Texture {
    let data: Vec<[u8; 4]> = fb.pixels.iter().map(|p| p.color).collect();
    Texture::new(fb.width, fb.height, data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_dimensions_and_pixels() {
        let mut fb = Framebuffer::new(4, 3);
        fb.pixels[0].color = [10, 20, 30, 255];
        let tex = framebuffer_to_texture(&fb);
        assert_eq!(tex.width(), 4);
        assert_eq!(tex.height(), 3);
        assert_eq!(tex.pixels()[0], [10, 20, 30, 255]);
    }
}
