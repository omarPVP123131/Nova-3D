//! Render-mode + backend tests (M7-91).

use nova3d::showcase::showcase_scene;
use nova3d::{RenderMode, Renderer};

fn hash(mode: RenderMode) -> u64 {
    let (scene, camera) = showcase_scene(4.0 / 3.0);
    Renderer::with_mode(256, 192, mode)
        .render(&scene, &camera)
        .hash()
}

#[test]
fn default_backend_is_software() {
    let r = Renderer::new(64, 48);
    assert_eq!(r.backend_name(), "software");
}

#[test]
fn modes_produce_distinct_frames() {
    let shaded = hash(RenderMode::Shaded);
    let depth = hash(RenderMode::Depth);
    let normals = hash(RenderMode::Normals);
    assert_ne!(shaded, depth, "shaded vs depth must differ");
    assert_ne!(shaded, normals, "shaded vs normals must differ");
    assert_ne!(depth, normals, "depth vs normals must differ");
}

#[test]
fn each_mode_is_deterministic() {
    for mode in [RenderMode::Shaded, RenderMode::Depth, RenderMode::Normals] {
        assert_eq!(hash(mode), hash(mode), "{mode:?} must be deterministic");
    }
}

#[test]
fn depth_mode_is_grayscale() {
    // Every rendered (non-background) pixel in depth mode must have R == G == B.
    let (scene, camera) = showcase_scene(4.0 / 3.0);
    let fb = Renderer::with_mode(128, 96, RenderMode::Depth).render(&scene, &camera);
    let bg = scene.background.clamp().to_rgba_bytes();
    for p in &fb.pixels {
        if p.color != bg {
            assert_eq!(p.color[0], p.color[1], "depth pixel R != G");
            assert_eq!(p.color[1], p.color[2], "depth pixel G != B");
        }
    }
}
