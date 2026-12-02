use nova3d::{Color, Texture};

#[test]
fn one_pixel_wide_and_one_pixel_high_have_valid_levels() {
    for (w, h, expected) in [
        (1, 8, vec![(1, 4), (1, 2), (1, 1)]),
        (8, 1, vec![(4, 1), (2, 1), (1, 1)]),
        (3, 7, vec![(1, 3), (1, 1)]),
    ] {
        let texture = Texture::solid(Color::WHITE, w, h);
        let dims: Vec<_> = texture
            .generate_mipmaps()
            .iter()
            .map(|t| (t.width(), t.height()))
            .collect();
        assert_eq!(dims, expected);
    }
}

#[test]
fn odd_dimensions_contribute_all_source_pixels() {
    // The original algorithm dropped the last row and column entirely.
    let mut pixels = vec![[0, 0, 0, 255]; 9];
    pixels[8] = [255, 255, 255, 255];
    let levels = Texture::new(3, 3, pixels).generate_mipmaps();
    assert_eq!((levels[0].width(), levels[0].height()), (1, 1));
    assert_eq!(levels[0].pixels()[0], [28, 28, 28, 255]);
}

#[test]
fn empty_texture_does_not_create_invalid_mips() {
    for (w, h) in [(0, 0), (0, 4), (4, 0)] {
        assert!(Texture::new(w, h, vec![]).generate_mipmaps().is_empty());
    }
}

#[test]
fn odd_area_is_weighted_across_boundary() {
    let t = Texture::new(
        5,
        1,
        vec![
            [0, 0, 0, 255],
            [0, 0, 0, 255],
            [255, 255, 255, 255],
            [0, 0, 0, 255],
            [0, 0, 0, 255],
        ],
    );
    let m = t.generate_mipmaps();
    assert_eq!((m[0].width(), m[0].height()), (2, 1));
    assert_eq!(m[0].pixels(), &[[51, 51, 51, 255], [51, 51, 51, 255]]);
    assert_eq!(m[1].pixels(), &[[51, 51, 51, 255]]);
}

#[test]
fn small_dimensions_always_reach_one_and_preserve_solid_color() {
    for w in 1..=17 {
        for h in 1..=17 {
            let levels = Texture::solid(Color::RED, w, h).generate_mipmaps();
            if w == 1 && h == 1 {
                assert!(levels.is_empty());
                continue;
            }
            let mut prev = (w, h);
            for t in &levels {
                assert_eq!(
                    (t.width(), t.height()),
                    ((prev.0 / 2).max(1), (prev.1 / 2).max(1))
                );
                assert_eq!(t.pixels().len(), (t.width() * t.height()) as usize);
                assert!(t.pixels().iter().all(|p| *p == [255, 0, 0, 255]));
                prev = (t.width(), t.height());
            }
            assert_eq!(prev, (1, 1));
        }
    }
}

#[test]
fn even_box_filter_rounds_and_averages_all_channels() {
    let t = Texture::new(
        2,
        2,
        vec![[0, 2, 1, 255], [1, 3, 2, 0], [2, 4, 3, 0], [3, 5, 4, 255]],
    );
    let levels = t.generate_mipmaps();
    assert_eq!(levels[0].pixels(), &[[2, 4, 3, 128]]);
}

#[test]
fn cached_levels_are_shared_and_mutation_invalidates_only_edited_clone() {
    let original = Texture::solid(Color::RED, 8, 8);
    let mut edited = original.clone();
    let first = original.cached_mipmaps().as_ptr();
    assert_eq!(first, edited.cached_mipmaps().as_ptr());
    edited.pixels_mut().fill([0, 0, 255, 255]);
    assert_eq!(original.cached_mipmaps().as_ptr(), first);
    assert_eq!(
        original.cached_mipmaps().last().unwrap().pixels()[0],
        [255, 0, 0, 255]
    );
    assert_eq!(
        edited.cached_mipmaps().last().unwrap().pixels()[0],
        [0, 0, 255, 255]
    );
    assert_ne!(first, edited.cached_mipmaps().as_ptr());
}
