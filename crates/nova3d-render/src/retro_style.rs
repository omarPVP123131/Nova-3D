//! Optional retro effects shared by CPU and GPU; not PS1 hardware emulation.
use crate::framebuffer::Framebuffer;

/// Settings applied independently to each rendered frame. The default is clean
/// and comfortable: no vertex snapping or color reduction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RetroSettings {
    /// Screen-space vertex grid in render pixels. 0 disables the effect;
    /// non-finite values and values outside 0.01..=64 disable it as well.
    pub vertex_snap: f32,
    /// Bits per RGB channel, 1..=7. 0 or 8 means no quantization;
    /// invalid values also disable quantization. Alpha is unaffected.
    pub color_bits: u8,
    /// Ordered Bayer 4x4 dithering, applied only with color quantization.
    pub dither: bool,
}

impl Default for RetroSettings {
    fn default() -> Self {
        Self {
            vertex_snap: 0.0,
            color_bits: 0,
            dither: false,
        }
    }
}
impl RetroSettings {
    /// Classic color and texture aesthetic without vertex motion by default.
    /// Texture filtering is a material setting, not changed here.
    pub fn classic() -> Self {
        Self {
            vertex_snap: 0.0,
            color_bits: 5,
            dither: true,
        }
    }
    /// Identical validation for both renderers.
    pub fn normalized(self) -> Self {
        let snap = if self.vertex_snap.is_finite() && (0.01..=64.0).contains(&self.vertex_snap) {
            self.vertex_snap
        } else {
            0.0
        };
        let bits = if (1..=7).contains(&self.color_bits) {
            self.color_bits
        } else {
            0
        };
        Self {
            vertex_snap: snap,
            color_bits: bits,
            dither: self.dither && bits != 0,
        }
    }
}

/// Legacy preview presets retained for existing callers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RetroLook {
    Classic,
    Clean,
}

/// Apply quantization as a full-frame effect. Preserves depth and alpha.
/// In both backends it must run after all other postprocessing to match.
pub fn apply_color_settings(frame: &mut Framebuffer, settings: RetroSettings) {
    let settings = settings.normalized();
    if settings.color_bits == 0 || frame.width == 0 {
        return;
    }
    const BAYER: [i32; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
    let levels = (1_i32 << settings.color_bits) - 1;
    for (i, p) in frame.pixels.iter_mut().enumerate() {
        let x = i % frame.width as usize;
        let y = i / frame.width as usize;
        let bias = if settings.dither {
            BAYER[(y % 4) * 4 + x % 4] - 8
        } else {
            0
        };
        for ch in &mut p.color[..3] {
            let shifted = (i32::from(*ch) + bias).clamp(0, 255);
            let level = (shifted * levels + 127) / 255;
            *ch = ((level * 255 + levels / 2) / levels) as u8;
        }
    }
}

/// Backwards-compatible CPU-only preview color API.
pub fn apply_color_look(frame: &mut Framebuffer, look: RetroLook) {
    let settings = if look == RetroLook::Classic {
        RetroSettings::classic()
    } else {
        RetroSettings::default()
    };
    apply_color_settings(frame, settings);
}
