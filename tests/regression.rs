//! Visual regression + determinism. The showcase frame is hashed; any change to
//! rendering that alters even one pixel fails the test with the new hash to
//! review. Rendering must also be byte-identical across repeated runs.

use nova3d::showcase::showcase_scene;
use nova3d::Renderer;

/// Golden hash of the showcase frame at 256x192, 4:3.
/// If you intentionally change rendering, update this to the value printed by
/// the failing assertion.
const SHOWCASE_HASH: u64 = 61789927923141071;

fn render_showcase() -> u64 {
    let (scene, camera) = showcase_scene(4.0 / 3.0);
    let renderer = Renderer::new(256, 192);
    renderer.render(&scene, &camera).hash()
}

#[test]
fn render_is_deterministic_across_runs() {
    let h1 = render_showcase();
    let h2 = render_showcase();
    assert_eq!(
        h1, h2,
        "renderer must be deterministic regardless of thread scheduling"
    );
}

#[test]
fn showcase_visual_regression() {
    let h = render_showcase();
    assert_eq!(
        h, SHOWCASE_HASH,
        "visual regression: showcase frame changed.\n\
         If this is intended, set SHOWCASE_HASH to {h} and re-run."
    );
}
