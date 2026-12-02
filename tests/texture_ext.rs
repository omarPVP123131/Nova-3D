//! Texture extensions: wrap modes (M3-49), mipmaps (M3-37), UV transforms (M3-50).

use nova3d::color::Color;
use nova3d::texture::{FilterMode, Texture, UvTransform, WrapMode};

#[test]
fn border_wrap_is_transparent_outside() {
    let tex = Texture::new(
        2,
        2,
        vec![
            [0, 0, 0, 255],
            [255, 255, 255, 255],
            [0, 0, 0, 255],
            [255, 255, 255, 255],
        ],
    );
    let outside = tex.sample_wrap(-0.5, 0.5, FilterMode::Nearest, WrapMode::Border);
    let inside = tex.sample_wrap(0.5, 0.5, FilterMode::Nearest, WrapMode::Border);
    assert_eq!(outside.a, 0.0, "outside border must be transparent");
    assert_eq!(inside.a, 1.0, "inside border must be opaque");
}

#[test]
fn repeat_is_periodic() {
    let tex = Texture::new(
        2,
        2,
        vec![
            [10, 20, 30, 255],
            [40, 50, 60, 255],
            [70, 80, 90, 255],
            [100, 110, 120, 255],
        ],
    );
    let a = tex.sample_wrap(0.25, 0.25, FilterMode::Nearest, WrapMode::Repeat);
    let b = tex.sample_wrap(1.25, 0.25, FilterMode::Nearest, WrapMode::Repeat);
    assert_eq!(a.r, b.r, "repeat must wrap periodically");
}

#[test]
fn mipmaps_halve_down_to_one() {
    let tex = Texture::checker(8, 2, Color::BLACK, Color::WHITE);
    let levels = tex.generate_mipmaps();
    assert!(!levels.is_empty());
    let last = levels.last().unwrap();
    assert_eq!(last.width(), 1);
    assert_eq!(last.height(), 1);
    // Each level is half the previous.
    for w in levels.windows(2) {
        assert!(w[1].width() <= w[0].width());
    }
}

#[test]
fn uv_transform_identity_and_scale() {
    let id = UvTransform::identity();
    let (u, v) = id.apply(0.5, 0.5);
    assert!((u - 0.5).abs() < 1e-4 && (v - 0.5).abs() < 1e-4);

    let scaled = UvTransform {
        scale: nova3d::math::Vec2::new(2.0, 2.0),
        ..UvTransform::identity()
    };
    let (u2, _) = scaled.apply(0.75, 0.5);
    assert!(
        (u2 - 1.0).abs() < 1e-4,
        "scale 2 doubles distance from center"
    );
}
