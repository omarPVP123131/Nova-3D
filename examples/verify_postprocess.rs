//! Verification: render showcase + gizmo overlay + vignette postprocess, then
//! print the frame report + ASCII preview headlessly.

use nova3d::diagnostics::{analyze, ascii_art};
use nova3d::gizmo;
use nova3d::math::Vec3;
use nova3d::postprocess::vignette;
use nova3d::showcase::showcase_scene;
use nova3d::{render_debug_lines, DebugLines, Renderer};

fn main() {
    let (scene, cam) = showcase_scene(4.0 / 3.0);
    let renderer = Renderer::new(200, 120);
    let mut fb = renderer.render(&scene, &cam);

    // Overlay gizmos: RGB world axes + a yellow AABB around the origin.
    let mut lines = DebugLines::new();
    gizmo::axes(&mut lines, Vec3::new(0.0, 0.0, 0.0), 2.0);
    gizmo::aabb(
        &mut lines,
        Vec3::new(-1.0, 0.0, -1.0),
        Vec3::new(1.0, 2.0, 1.0),
        [255, 255, 0, 255],
    );
    render_debug_lines(&mut fb, &lines, &cam);

    // Postprocess: vignette darkens the corners.
    vignette(&mut fb, 0.5);

    let bg = scene.background.clamp().to_rgba_bytes();
    println!("{}", analyze(&fb, bg).to_text());
    println!("{}", ascii_art(&fb, 80));
}
