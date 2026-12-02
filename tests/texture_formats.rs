use nova3d::{Color, Texture};
use std::path::PathBuf;

fn temp_file(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("nova3d-{}-{}", std::process::id(), name))
}

#[test]
fn checker_more_cells_than_pixels_does_not_panic() {
    let tex = Texture::checker(2, 50, Color::BLACK, Color::WHITE);
    assert_eq!((tex.width(), tex.height()), (2, 2));
    assert_eq!(tex.pixels().len(), 4);
    assert_ne!(tex.pixels()[0], tex.pixels()[1]);
}

#[test]
fn checker_zero_cells_uses_safe_cell_size() {
    let tex = Texture::checker(2, 0, Color::BLACK, Color::WHITE);
    assert_eq!(tex.pixels().len(), 4);
}

#[test]
fn loads_png_and_jpeg_with_default_features() {
    for (name, format) in [
        ("texture.png", image::ImageFormat::Png),
        ("texture.jpg", image::ImageFormat::Jpeg),
    ] {
        let path = temp_file(name);
        let pixels = [255u8, 0, 0, 0, 255, 0, 0, 0, 255, 255, 255, 255];
        image::save_buffer_with_format(&path, &pixels, 2, 2, image::ColorType::Rgb8, format)
            .unwrap();
        let texture = Texture::load(&path).expect("format should load");
        assert_eq!((texture.width(), texture.height()), (2, 2));
        assert_eq!(texture.pixels().len(), 4);
        std::fs::remove_file(path).unwrap();
    }
}
