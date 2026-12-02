//! Headless observability tests — verify we can inspect the engine without a
//! display: frame analysis, ASCII preview, world summary, profiling.

use nova3d::diagnostics::{analyze, ascii_art, world_summary, FrameReport, Profile};
use nova3d::ecs::World;
use nova3d::showcase::showcase_scene;
use nova3d::Renderer;

#[test]
fn analyze_reports_rendered_content() {
    let (scene, camera) = showcase_scene(4.0 / 3.0);
    let bg = scene.background.clamp().to_rgba_bytes();
    let fb = Renderer::new(256, 192).render(&scene, &camera);
    let r: FrameReport = analyze(&fb, bg);

    assert_eq!(r.width, 256);
    assert_eq!(r.height, 192);
    assert!(
        r.coverage > 0.0 && r.coverage < 1.0,
        "coverage out of range: {}",
        r.coverage
    );
    let (x0, y0, x1, y1) = r.content_bbox.expect("showcase must render something");
    assert!(x0 <= x1 && y0 <= y1);
    assert!(x1 < 256 && y1 < 192);
    // Something is closer than the far plane.
    assert!(r.depth_min < r.depth_max, "depth range must be non-trivial");
    assert!(r.depth_max <= 1.0 && r.depth_min >= 0.0);
}

#[test]
fn ascii_preview_has_content_for_rendered_frame() {
    let (scene, camera) = showcase_scene(4.0 / 3.0);
    let fb = Renderer::new(256, 192).render(&scene, &camera);
    let art = ascii_art(&fb, 80);
    let non_space = art.chars().filter(|&c| c != ' ' && c != '\n').count();
    assert!(non_space > 200, "ASCII preview too sparse: {non_space}");
    assert!(art.lines().count() > 10);
}

#[test]
fn ascii_preview_blank_frame_is_empty() {
    let mut fb = nova3d::Framebuffer::new(64, 32);
    fb.clear(nova3d::Color::BLACK);
    let art = ascii_art(&fb, 32);
    let non_space = art.chars().filter(|&c| c != ' ' && c != '\n').count();
    assert_eq!(non_space, 0, "blank frame must produce only spaces");
}

#[test]
fn world_summary_reports_population() {
    let mut w = World::new();
    #[derive(Copy, Clone)]
    #[allow(dead_code)]
    struct A(f32);
    #[derive(Copy, Clone)]
    #[allow(dead_code)]
    struct B(f32);
    for _ in 0..10 {
        w.spawn((A(1.0), B(2.0)));
    }
    let s = world_summary(&w);
    assert!(s.contains("10 entities"), "{s}");
    assert!(s.contains("2 component types"), "{s}");
    assert!(s.contains("20 total components"), "{s}");
}

#[test]
fn profile_records_and_sorts() {
    let mut p = Profile::new();
    p.record("fast", 0.1);
    p.record("slow", 5.0);
    p.record("mid", 1.0);
    let s = p.summary();
    // Sorted descending: "slow" must appear before "fast".
    assert!(s.find("slow").unwrap() < s.find("fast").unwrap());
    assert!((p.total_ms() - 6.1).abs() < 1e-3);
}
