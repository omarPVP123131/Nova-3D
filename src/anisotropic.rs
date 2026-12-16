//! Anisotropic filtering approximation (roadmap M3-38): sample along the
//! texture coordinate gradient footprint and average.

use nova3d_core::color::Color;
use nova3d_core::texture::{FilterMode, Texture};

/// Sample with an anisotropic approximation: take `samples` taps along the
/// gradient direction `(du, dv)` and average.
pub fn sample_anisotropic(
    tex: &Texture,
    u: f32,
    v: f32,
    du: f32,
    dv: f32,
    samples: u32,
    filter: FilterMode,
) -> Color {
    let n = samples.max(1) as f32;
    let mut acc = Color::BLACK;
    for i in 0..samples {
        let t = i as f32 / n - 0.5;
        acc += tex.sample(u + du * t, v + dv * t, filter);
    }
    acc * (1.0 / n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_valid_color() {
        let tex = Texture::solid(Color::rgb(0.5, 0.5, 0.5), 4, 4);
        let c = sample_anisotropic(&tex, 0.5, 0.5, 0.1, 0.0, 4, FilterMode::Bilinear);
        assert!((c.r - 0.5).abs() < 0.01);
    }
}
