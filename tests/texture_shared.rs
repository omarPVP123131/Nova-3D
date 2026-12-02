use nova3d::{Color, Texture};

#[test]
fn clones_share_pixels_until_mutated() {
    let original = Texture::solid(Color::RED, 2, 2);
    let mut edited = original.clone();
    assert_eq!(original.revision(), edited.revision());
    assert_eq!(original.pixels().as_ptr(), edited.pixels().as_ptr());
    edited.pixels_mut()[0] = [0, 0, 255, 255];
    assert_ne!(original.revision(), edited.revision());
    assert_ne!(original.pixels().as_ptr(), edited.pixels().as_ptr());
    assert_eq!(original.pixels()[0], [255, 0, 0, 255]);
    assert_eq!(edited.pixels()[0], [0, 0, 255, 255]);
    assert_eq!(
        (edited.width(), edited.height(), edited.pixels().len()),
        (2, 2, 4)
    );
}

#[test]
fn every_mutable_access_gets_a_new_version_even_without_a_change() {
    let mut texture = Texture::solid(Color::RED, 1, 1);
    let a = texture.revision();
    let _ = texture.pixels_mut();
    let b = texture.revision();
    let _ = texture.pixels_mut();
    assert_ne!(a, b);
    assert_ne!(b, texture.revision());
}

#[test]
fn independently_created_identical_textures_have_distinct_versions() {
    let a = Texture::solid(Color::RED, 1, 1);
    let b = Texture::solid(Color::RED, 1, 1);
    assert_eq!(a.pixels(), b.pixels());
    assert_ne!(a.revision(), b.revision());
}

#[test]
fn version_ids_are_unique_across_threads() {
    let handles: Vec<_> = (0..8)
        .map(|_| {
            std::thread::spawn(|| {
                (0..128)
                    .map(|_| Texture::solid(Color::WHITE, 1, 1).revision())
                    .collect::<Vec<_>>()
            })
        })
        .collect();
    let ids: Vec<_> = handles
        .into_iter()
        .flat_map(|h| h.join().unwrap())
        .collect();
    let unique: std::collections::HashSet<_> = ids.iter().copied().collect();
    assert_eq!(ids.len(), unique.len());
}
