//! MSAA / supersampling tests (M2-25).

use nova3d::showcase::showcase_scene;
use nova3d::{Renderer, SoftwareBackend};

fn render(msaa: u32) -> u64 {
    let (scene, camera) = showcase_scene(4.0 / 3.0);
    let backend = SoftwareBackend {
        msaa,
        ..SoftwareBackend::new(128, 96)
    };
    let r = Renderer::with_backend(128, 96, Box::new(backend));
    assert_eq!(r.backend_name(), "software");
    let fb = r.render(&scene, &camera);
    assert_eq!((fb.width, fb.height), (128, 96));
    fb.hash()
}

#[test]
fn msaa_smooths_differently_than_off() {
    let off = render(1);
    let on = render(2);
    assert_ne!(off, on, "MSAA must produce a different (smoother) frame");
}

#[test]
fn msaa_is_deterministic() {
    assert_eq!(render(2), render(2));
}
