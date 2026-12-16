//! Procedural materials/textures (roadmap M3-47): generate textures from noise.

use nova3d_core::color::Color;
use crate::noise::fbm;
use nova3d_core::texture::Texture;

/// Generate a grayscale marble-like texture from fractal noise.
pub fn noise_texture(size: u32, seed: u32, dark: Color, light: Color) -> Texture {
    let mut data = vec![[0u8; 4]; (size * size) as usize];
    for y in 0..size {
        for x in 0..size {
            let n = fbm(x as f32 * 0.1, y as f32 * 0.1, 4, seed);
            let c = dark.lerp(light, n.clamp(0.0, 1.0)).to_rgba_bytes();
            data[(y * size + x) as usize] = c;
        }
    }
    Texture::new(size, size, data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn produces_full_size_texture() {
        let tex = noise_texture(16, 7, Color::BLACK, Color::WHITE);
        assert_eq!(tex.width(), 16);
        assert_eq!(tex.height(), 16);
        assert_eq!(tex.pixels().len(), 256);
    }
}
