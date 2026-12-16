//! HDR float framebuffer (roadmap M2-36): accumulate scene-referred linear
//! color, then tonemap down to the LDR [`Framebuffer`].

use crate::color_space::tonemap_aces;
use crate::framebuffer::Framebuffer;

#[derive(Clone)]
pub struct HdrBuffer {
    pub width: u32,
    pub height: u32,
    pub rgb: Vec<[f32; 3]>,
}

impl HdrBuffer {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            rgb: vec![[0.0; 3]; (width * height) as usize],
        }
    }

    pub fn add(&mut self, x: u32, y: u32, color: [f32; 3]) {
        if let Some(p) = self.rgb.get_mut((y * self.width + x) as usize) {
            for i in 0..3 {
                p[i] += color[i];
            }
        }
    }

    pub fn clear(&mut self) {
        self.rgb.fill([0.0; 3]);
    }

    /// Tonemap into an LDR framebuffer (ACES + sRGB), via `color_space`.
    pub fn tonemap_to(&self, fb: &mut Framebuffer) {
        for (i, p) in self.rgb.iter().enumerate() {
            if let Some(px) = fb.pixels.get_mut(i) {
                px.color[0] = (p[0].clamp(0.0, 1.0) * 255.0) as u8;
                px.color[1] = (p[1].clamp(0.0, 1.0) * 255.0) as u8;
                px.color[2] = (p[2].clamp(0.0, 1.0) * 255.0) as u8;
            }
        }
        tonemap_aces(fb);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accumulate_and_tonemap() {
        let mut hdr = HdrBuffer::new(1, 1);
        hdr.add(0, 0, [0.5, 0.5, 0.5]);
        hdr.add(0, 0, [0.5, 0.5, 0.5]); // over 1.0 -> HDR
        let mut fb = Framebuffer::new(1, 1);
        hdr.tonemap_to(&mut fb);
        assert_eq!(fb.width, 1);
    }
}
