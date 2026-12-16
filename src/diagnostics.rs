//! Headless observability — see what the engine is doing *without* a display.
//!
//! - [`analyze`] a rendered [`Framebuffer`] into a structured [`FrameReport`]
//!   (coverage, content bbox, depth range, color variety).
//! - [`ascii_art`] renders a frame to a text preview you can read in a terminal.
//! - [`world_summary`] reports ECS population.
//! - [`Profile`] times pipeline stages headlessly (roadmap M8-115).

use crate::ecs::World;
use nova3d_render::framebuffer::Framebuffer;
use std::collections::HashSet;
use std::time::Instant;

/// Structured analysis of a rendered frame.
#[derive(Clone, Debug)]
pub struct FrameReport {
    pub width: u32,
    pub height: u32,
    /// Fraction of pixels that differ from the background.
    pub coverage: f32,
    /// `(min_x, min_y, max_x, max_y)` of rendered content, if any.
    pub content_bbox: Option<(u32, u32, u32, u32)>,
    pub mean_rgb: [f32; 3],
    pub lum_min: f32,
    pub lum_max: f32,
    pub lum_mean: f32,
    /// Depth range over rendered pixels (0 = near, 1 = far).
    pub depth_min: f32,
    pub depth_max: f32,
    pub depth_mean: f32,
    /// Distinct quantized colors across the whole frame.
    pub distinct_colors: usize,
}

/// Analyze a framebuffer. `background` is the scene background as RGBA bytes.
pub fn analyze(fb: &Framebuffer, background: [u8; 4]) -> FrameReport {
    let n = fb.pixels.len().max(1);
    let (mut sr, mut sg, mut sb) = (0u64, 0u64, 0u64);
    let mut nonbg = 0u64;
    let (mut min_x, mut min_y) = (u32::MAX, u32::MAX);
    let (mut max_x, mut max_y) = (0u32, 0u32);
    let (mut lum_min, mut lum_max, mut lum_sum) = (1.0f32, 0.0f32, 0.0f32);
    let (mut d_min, mut d_max, mut d_sum) = (1.0f32, 0.0f32, 0.0f32);
    let mut colors = HashSet::new();

    for (i, p) in fb.pixels.iter().enumerate() {
        let [r, g, b, a] = p.color;
        sr += r as u64;
        sg += g as u64;
        sb += b as u64;
        let lum = (0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32) / 255.0;
        colors.insert((r / 16, g / 16, b / 16));

        if [r, g, b, a] != background {
            nonbg += 1;
            let x = (i as u32) % fb.width;
            let y = (i as u32) / fb.width;
            if x < min_x {
                min_x = x;
            }
            if x > max_x {
                max_x = x;
            }
            if y < min_y {
                min_y = y;
            }
            if y > max_y {
                max_y = y;
            }
            if lum < lum_min {
                lum_min = lum;
            }
            if lum > lum_max {
                lum_max = lum;
            }
            lum_sum += lum;
            if p.depth < d_min {
                d_min = p.depth;
            }
            if p.depth > d_max {
                d_max = p.depth;
            }
            d_sum += p.depth;
        }
    }

    let coverage = nonbg as f32 / n as f32;
    let content_bbox = (nonbg > 0).then_some((min_x, min_y, max_x, max_y));
    let (lum_min, lum_max, lum_mean) = if nonbg > 0 {
        (lum_min, lum_max, lum_sum / nonbg as f32)
    } else {
        (0.0, 0.0, 0.0)
    };
    let (depth_min, depth_max, depth_mean) = if nonbg > 0 {
        (d_min, d_max, d_sum / nonbg as f32)
    } else {
        (1.0, 1.0, 1.0)
    };

    FrameReport {
        width: fb.width,
        height: fb.height,
        coverage,
        content_bbox,
        mean_rgb: [
            sr as f32 / n as f32,
            sg as f32 / n as f32,
            sb as f32 / n as f32,
        ],
        lum_min,
        lum_max,
        lum_mean,
        depth_min,
        depth_max,
        depth_mean,
        distinct_colors: colors.len(),
    }
}

impl FrameReport {
    /// One-line human-readable summary.
    pub fn to_text(&self) -> String {
        let bbox = match self.content_bbox {
            Some((x0, y0, x1, y1)) => format!("({x0},{y0})-({x1},{y1})"),
            None => "none".to_string(),
        };
        format!(
            "frame {}x{} | coverage {:.1}% | bbox {} | mean rgb ({:.0},{:.0},{:.0}) | lum [{:.2}-{:.2}] \u{03bc}{:.2} | depth [{:.3}-{:.3}] \u{03bc}{:.3} | {} colors",
            self.width,
            self.height,
            self.coverage * 100.0,
            bbox,
            self.mean_rgb[0],
            self.mean_rgb[1],
            self.mean_rgb[2],
            self.lum_min,
            self.lum_max,
            self.lum_mean,
            self.depth_min,
            self.depth_max,
            self.depth_mean,
            self.distinct_colors
        )
    }
}

const RAMP: &[u8] = b" .:-=+*#%@";

/// Render a framebuffer to an ASCII preview `cols` characters wide.
pub fn ascii_art(fb: &Framebuffer, cols: u32) -> String {
    let cols = cols.max(1);
    let rows = ((cols as f32) * (fb.height as f32) / (fb.width as f32).max(1.0))
        .round()
        .max(1.0) as u32;
    let sx = (fb.width as f32 / cols as f32).max(1.0);
    let sy = (fb.height as f32 / rows as f32).max(1.0);
    let last = (RAMP.len() - 1) as f32;
    let mut out = String::with_capacity((cols * rows + rows) as usize);
    for r in 0..rows {
        for c in 0..cols {
            let x = (((c as f32 + 0.5) * sx) as u32).min(fb.width - 1);
            let y = (((r as f32 + 0.5) * sy) as u32).min(fb.height - 1);
            let p = &fb.pixels[(y * fb.width + x) as usize];
            let lum =
                (0.299 * p.color[0] as f32 + 0.587 * p.color[1] as f32 + 0.114 * p.color[2] as f32)
                    / 255.0;
            let idx = (lum * last).round() as usize;
            out.push(RAMP[idx] as char);
        }
        out.push('\n');
    }
    out
}

/// One-line ECS population summary.
pub fn world_summary(world: &World) -> String {
    format!(
        "world: {} entities, {} component types, {} total components",
        world.entity_count(),
        world.storage_count(),
        world.total_components()
    )
}

/// Lightweight per-stage profiler (M8-115).
#[derive(Clone, Debug, Default)]
pub struct Profile {
    records: Vec<(String, f64)>,
}

impl Profile {
    pub fn new() -> Self {
        Self {
            records: Vec::new(),
        }
    }
    pub fn record(&mut self, name: &str, ms: f64) {
        self.records.push((name.to_string(), ms));
    }
    /// Sort stages by duration (desc) and format as text.
    pub fn summary(&self) -> String {
        let mut recs = self.records.clone();
        recs.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        let mut s = String::from("profile (ms, descending):\n");
        for (n, ms) in &recs {
            s += &format!("  {n:<24} {ms:>8.3}\n");
        }
        s
    }
    pub fn total_ms(&self) -> f64 {
        self.records.iter().map(|(_, ms)| ms).sum()
    }
}

/// Time a closure and record it under `name`.
pub fn time<R>(profile: &mut Profile, name: &str, f: impl FnOnce() -> R) -> R {
    let t = Instant::now();
    let r = f();
    profile.record(name, t.elapsed().as_secs_f64() * 1000.0);
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fb_with(width: u32, height: u32, fill: [u8; 4], depth: f32) -> Framebuffer {
        let mut fb = Framebuffer::new(width, height);
        for p in &mut fb.pixels {
            p.color = fill;
            p.depth = depth;
        }
        fb
    }

    #[test]
    fn blank_frame_has_zero_coverage() {
        let fb = fb_with(8, 8, [10, 10, 10, 255], 1.0);
        let r = analyze(&fb, [10, 10, 10, 255]);
        assert!((r.coverage - 0.0).abs() < 1e-6);
        assert!(r.content_bbox.is_none());
    }

    #[test]
    fn ascii_blank_is_mostly_spaces() {
        let fb = fb_with(16, 8, [0, 0, 0, 255], 1.0);
        let art = ascii_art(&fb, 16);
        let spaces = art.chars().filter(|&c| c == ' ').count();
        assert!(
            spaces > art.chars().count() / 2,
            "blank frame should be mostly spaces"
        );
    }

    #[test]
    fn ascii_filled_has_content() {
        let fb = fb_with(16, 8, [255, 255, 255, 255], 1.0);
        let art = ascii_art(&fb, 16);
        assert!(art.contains('@') || art.contains('%') || art.contains('#'));
    }
}

/// FPS derived from measured per-frame durations. This describes only what was
/// timed, not presentation, vsync, or a complete game loop unless those were
/// included in the supplied durations. Extreme individual frames are noisy.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameRateStats {
    pub frames: usize,
    pub avg_fps: f64,
    pub min_fps: f64,
    pub max_fps: f64,
}

impl FrameRateStats {
    /// Reject missing, non-positive or non-finite samples instead of silently
    /// reporting an invalid rate. Average is frames / total elapsed frame time,
    /// not the arithmetic mean of each instantaneous FPS.
    pub fn from_frame_times_ms(times: &[f64]) -> Option<Self> {
        if times.is_empty() || times.iter().any(|t| !t.is_finite() || *t <= 0.0) {
            return None;
        }
        let mut sum = 0.0;
        let mut min_ms = f64::INFINITY;
        let mut max_ms = 0.0f64;
        for &ms in times {
            sum += ms;
            min_ms = min_ms.min(ms);
            max_ms = max_ms.max(ms);
        }
        if !sum.is_finite() || !(1000.0 / min_ms).is_finite() {
            return None;
        }
        Some(Self {
            frames: times.len(),
            avg_fps: times.len() as f64 * 1000.0 / sum,
            min_fps: 1000.0 / max_ms,
            max_fps: 1000.0 / min_ms,
        })
    }
}
