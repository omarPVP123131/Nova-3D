//! Debug line renderer tests (M2-33).

use nova3d::debug_lines::{draw_line, project};
use nova3d::math::Vec3;
use nova3d::{render_debug_lines, Camera, Color, DebugLines, Framebuffer};

#[test]
fn draw_line_sets_pixels_along_segment() {
    let mut fb = Framebuffer::new(100, 100);
    fb.clear(Color::BLACK);
    draw_line(&mut fb, 10, 50, 90, 50, [255, 255, 255, 255]);
    assert_eq!(fb.get(50, 50).color, [255, 255, 255, 255]);
    assert_eq!(fb.get(10, 50).color, [255, 255, 255, 255]);
}

#[test]
fn project_maps_origin_to_screen_center() {
    let vp = Camera::new(
        Vec3::new(0.0, 0.0, 5.0),
        Vec3::ZERO,
        60.0_f32.to_radians(),
        1.0,
    )
    .view_projection();
    assert_eq!(project(&vp, Vec3::ZERO, 100.0, 100.0), Some((50, 50)));
}

#[test]
fn render_overlay_draws_segments() {
    let cam = Camera::new(
        Vec3::new(0.0, 0.0, 5.0),
        Vec3::ZERO,
        60.0_f32.to_radians(),
        1.0,
    );
    let mut fb = Framebuffer::new(100, 100);
    fb.clear(Color::BLACK);
    let mut lines = DebugLines::new();
    lines.line(
        Vec3::new(-2.0, 0.0, 0.0),
        Vec3::new(2.0, 0.0, 0.0),
        [255, 0, 0, 255],
    );
    render_debug_lines(&mut fb, &lines, &cam);
    let red = fb
        .pixels
        .iter()
        .filter(|p| p.color == [255, 0, 0, 255])
        .count();
    assert!(red > 0, "overlay must draw red pixels");
}
