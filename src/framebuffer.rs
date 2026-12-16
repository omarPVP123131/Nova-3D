//! Render target: a color buffer paired with a depth (Z) buffer.
//!
//! The color and depth for each pixel are stored together in a single [`Pixel`]
//! so that the rasterizer can hand out disjoint mutable slices per CPU band
//! without any locking.

use nova3d_core::color::Color;
use image::{ImageBuffer, Rgba};
use std::path::Path;

#[derive(Clone, Copy, Debug)]
pub struct Pixel {
    pub color: [u8; 4],
    pub depth: f32,
}

impl Default for Pixel {
    fn default() -> Self {
        Self {
            color: [0, 0, 0, 255],
            depth: 1.0,
        }
    }
}

pub struct Framebuffer {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<Pixel>,
}

impl Framebuffer {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            pixels: vec![Pixel::default(); (width * height) as usize],
        }
    }

    /// Allocate a framebuffer already initialized to a background color.
    pub fn new_cleared(width: u32, height: u32, bg: Color) -> Self {
        let pixel = Pixel {
            color: bg.clamp().to_rgba_bytes(),
            depth: 1.0,
        };
        Self {
            width,
            height,
            pixels: vec![pixel; (width * height) as usize],
        }
    }

    /// Reset every pixel to `bg` and every depth to 1.0 (far).
    pub fn clear(&mut self, bg: Color) {
        let bg = bg.clamp().to_rgba_bytes();
        for p in &mut self.pixels {
            p.color = bg;
            p.depth = 1.0;
        }
    }

    /// Write the color buffer out as a PNG file.
    pub fn save_png<P: AsRef<Path>>(&self, path: P) -> Result<(), String> {
        let mut raw = Vec::with_capacity((self.width * self.height * 4) as usize);
        for p in &self.pixels {
            raw.extend_from_slice(&p.color);
        }
        let img: ImageBuffer<Rgba<u8>, Vec<u8>> =
            ImageBuffer::from_raw(self.width, self.height, raw)
                .ok_or_else(|| "framebuffer dimensions mismatch".to_string())?;
        img.save(path).map_err(|e| e.to_string())
    }

    pub fn get(&self, x: u32, y: u32) -> Pixel {
        self.pixels[(y * self.width + x) as usize]
    }

    /// Set a single pixel (no-op if out of bounds) — the basis for scissored draws.
    pub fn set_pixel(&mut self, x: i32, y: i32, color: [u8; 4]) {
        if (0..self.width as i32).contains(&x) && (0..self.height as i32).contains(&y) {
            self.pixels[(y as u32 * self.width + x as u32) as usize].color = color;
        }
    }

    /// Fill an axis-aligned rect (scissor primitive), in-bounds only.
    pub fn clear_rect(&mut self, x: u32, y: u32, w: u32, h: u32, color: [u8; 4]) {
        for yy in y..(y + h).min(self.height) {
            for xx in x..(x + w).min(self.width) {
                self.pixels[(yy * self.width + xx) as usize].color = color;
            }
        }
    }

    /// Deterministic FNV-1a 64-bit hash of the color buffer. Two frames with
    /// identical pixels always hash equal — the basis for visual regression
    /// and determinism tests.
    pub fn hash(&self) -> u64 {
        const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
        const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;
        let mut h = FNV_OFFSET;
        for p in &self.pixels {
            for byte in &p.color {
                h ^= *byte as u64;
                h = h.wrapping_mul(FNV_PRIME);
            }
        }
        h
    }

    /// Fraction of pixels equal to `bg` (handy for "is the frame blank" checks).
    pub fn background_fraction(&self, bg: [u8; 4]) -> f32 {
        if self.pixels.is_empty() {
            return 1.0;
        }
        let bg_count = self.pixels.iter().filter(|p| p.color == bg).count();
        bg_count as f32 / self.pixels.len() as f32
    }
}
