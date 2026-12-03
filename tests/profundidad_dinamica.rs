//! Screen-space depth regressions: constant-depth overlap and a genuinely nearer surface.
use nova3d::backend::RenderMode;
use nova3d::color::Color;
use nova3d::framebuffer::Framebuffer;
use nova3d::material::{Material, ShadeMode};
use nova3d::math::{Vec2, Vec3};
use nova3d::rasterizer::{rasterize_band, ProjectedVertex, SetupTri};

fn tri(points: [(f32, f32); 3], depth: f32, color: Color) -> SetupTri {
    let v = points.map(|(sx, sy)| ProjectedVertex {
        sx,
        sy,
        depth,
        inv_w: 1.0,
        world_pos: Vec3::ZERO,
        normal: Vec3::new(0.0, 0.0, 1.0),
        uv: Vec2::new(0.0, 0.0),
        color,
    });
    SetupTri {
        v,
        material: 0,
        flat_normal: Vec3::new(0.0, 0.0, 1.0),
        shade_mode: ShadeMode::Gouraud,
    }
}
fn render(tris: &[SetupTri]) -> Framebuffer {
    let mut frame = Framebuffer::new(320, 240);
    let mat = Material::matte(Color::WHITE);
    rasterize_band(
        &mut frame.pixels,
        0,
        320,
        tris,
        &[&mat],
        &[],
        Vec3::ZERO,
        false,
        RenderMode::Shaded,
        None,
    );
    frame
}
#[test]
fn equal_constant_depth_preserves_first_triangle_without_speckles() {
    let first = tri(
        [(25.3, 10.7), (301.1, 44.6), (41.4, 222.3)],
        0.73,
        Color::RED,
    );
    let second = tri(
        [(38.2, 18.1), (308.7, 46.1), (61.8, 219.8)],
        0.73,
        Color::BLUE,
    );
    let a = render(std::slice::from_ref(&first));
    let b = render(&[first, second]);
    let changed = a
        .pixels
        .iter()
        .zip(&b.pixels)
        .filter(|(a, b)| a.depth < 1.0 && a.color[0] > 200 && b.color[2] > 200)
        .count();
    assert_eq!(
        changed, 0,
        "later coplanar fragments incorrectly replaced {changed} first fragments"
    );
}
#[test]
fn genuinely_nearer_constant_depth_wins_independent_of_draw_order() {
    let far = tri(
        [(25.3, 10.7), (301.1, 44.6), (41.4, 222.3)],
        0.73,
        Color::RED,
    );
    let near = tri(
        [(38.2, 18.1), (308.7, 46.1), (61.8, 219.8)],
        0.72,
        Color::BLUE,
    );
    let a = render(&[far.clone(), near.clone()]);
    let b = render(&[near, far]);
    assert_eq!(
        a.pixels.iter().map(|p| p.color).collect::<Vec<_>>(),
        b.pixels.iter().map(|p| p.color).collect::<Vec<_>>()
    );
}
