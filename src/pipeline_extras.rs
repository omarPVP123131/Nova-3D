#![allow(clippy::all)]
//! Pipeline extras: texture compression (M3-39), PBR material model (M3-41),
//! material graph (M3-46), texture streaming (M3-48).

use nova3d_core::color::Color;
use nova3d_math::Vec2;

// ---- BC1 texture decompression (M3-39) ----

/// Decompress a single 4×4 BC1 block into 16 RGBA pixels.
pub fn decompress_bc1(block: &[u8; 8]) -> [[u8; 4]; 16] {
    let c0 = u16::from_le_bytes([block[0], block[1]]);
    let c1 = u16::from_le_bytes([block[2], block[3]]);
    let bits = u32::from_le_bytes([block[4], block[5], block[6], block[7]]);
    let decode = |c: u16| -> [u8; 4] {
        [
            (((c >> 11) & 0x1F) as u32 * 255 / 31) as u8,
            (((c >> 5) & 0x3F) as u32 * 255 / 63) as u8,
            ((c & 0x1F) as u32 * 255 / 31) as u8,
            255,
        ]
    };
    let p0 = decode(c0);
    let p1 = decode(c1);
    let palette = if c0 > c1 {
        [
            p0,
            p1,
            [
                (p0[0] as u16 * 2 + p1[0] as u16) as u8 / 3,
                (p0[1] as u16 * 2 + p1[1] as u16) as u8 / 3,
                (p0[2] as u16 * 2 + p1[2] as u16) as u8 / 3,
                255,
            ],
            [
                (p0[0] as u16 + p1[0] as u16 * 2) as u8 / 3,
                (p0[1] as u16 + p1[1] as u16 * 2) as u8 / 3,
                (p0[2] as u16 + p1[2] as u16 * 2) as u8 / 3,
                255,
            ],
        ]
    } else {
        [
            p0,
            p1,
            [
                (p0[0] as u16 + p1[0] as u16) as u8 / 2,
                (p0[1] as u16 + p1[1] as u16) as u8 / 2,
                (p0[2] as u16 + p1[2] as u16) as u8 / 2,
                255,
            ],
            [0, 0, 0, 0],
        ]
    };
    let mut out = [[0u8; 4]; 16];
    for i in 0..16 {
        let idx = ((bits >> (i * 2)) & 0x3) as usize;
        out[i] = palette[idx];
    }
    out
}

// ---- PBR material model (M3-41) ----

/// Metalness-roughness PBR material parameters.
#[derive(Clone, Debug)]
pub struct PbrMaterial {
    pub base_color: Color,
    pub metallic: f32,
    pub roughness: f32,
    pub emissive: Color,
}

impl Default for PbrMaterial {
    fn default() -> Self {
        Self {
            base_color: Color::rgb(0.8, 0.8, 0.8),
            metallic: 0.0,
            roughness: 0.5,
            emissive: Color::BLACK,
        }
    }
}

impl PbrMaterial {
    /// Compute F0 (reflectance at normal incidence) for the Fresnel term.
    pub fn f0(&self) -> Color {
        let dielectric = 0.04;
        Color::rgb(
            dielectric * (1.0 - self.metallic) + self.base_color.r * self.metallic,
            dielectric * (1.0 - self.metallic) + self.base_color.g * self.metallic,
            dielectric * (1.0 - self.metallic) + self.base_color.b * self.metallic,
        )
    }
}

// ---- Material node graph (M3-46) ----

/// A simple material expression tree node.
#[derive(Clone, Debug)]
pub enum MatNode {
    Constant(Color),
    Multiply(Box<MatNode>, Box<MatNode>),
    Add(Box<MatNode>, Box<MatNode>),
    Mix(Box<MatNode>, Box<MatNode>, f32),
}

impl MatNode {
    pub fn evaluate(&self, uv: Vec2) -> Color {
        match self {
            MatNode::Constant(c) => *c,
            MatNode::Multiply(a, b) => a.evaluate(uv) * b.evaluate(uv),
            MatNode::Add(a, b) => a.evaluate(uv) + b.evaluate(uv),
            MatNode::Mix(a, b, t) => a.evaluate(uv).lerp(b.evaluate(uv), *t),
        }
    }
}

// ---- Texture streaming (M3-48) ----

/// Tracks which mip level is loaded for each texture.
#[derive(Clone, Debug, Default)]
pub struct TextureStreamer {
    pub loaded_lods: std::collections::HashMap<u32, u32>,
    pub budget_mib: f32,
}

impl TextureStreamer {
    pub fn new(budget_mib: f32) -> Self {
        Self {
            loaded_lods: std::collections::HashMap::new(),
            budget_mib,
        }
    }
    pub fn request_lod(&mut self, texture_id: u32, lod: u32) {
        self.loaded_lods.insert(texture_id, lod);
    }
    pub fn current_lod(&self, texture_id: u32) -> u32 {
        self.loaded_lods.get(&texture_id).copied().unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bc1_decompresses_16_pixels() {
        let block = [0x00, 0xF8, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]; // red + black
        let pixels = decompress_bc1(&block);
        assert_eq!(pixels.len(), 16);
        assert_eq!(pixels[0][0], 255); // red channel of first pixel
    }

    #[test]
    fn pbr_f0_metal_vs_dielectric() {
        let metal = PbrMaterial {
            metallic: 1.0,
            base_color: Color::rgb(1.0, 0.7, 0.3),
            ..Default::default()
        };
        let f0 = metal.f0();
        assert!((f0.r - 1.0).abs() < 1e-3);
    }

    #[test]
    fn material_graph_evaluates() {
        let tree = MatNode::Mix(
            Box::new(MatNode::Constant(Color::RED)),
            Box::new(MatNode::Constant(Color::BLUE)),
            0.5,
        );
        let c = tree.evaluate(Vec2::ZERO);
        assert!((c.r - 0.5).abs() < 1e-3 && (c.b - 0.5).abs() < 1e-3);
    }

    #[test]
    fn texture_streamer_tracks_lod() {
        let mut s = TextureStreamer::new(64.0);
        s.request_lod(0, 2);
        assert_eq!(s.current_lod(0), 2);
        assert_eq!(s.current_lod(99), 0);
    }
}
