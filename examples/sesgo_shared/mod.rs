//! Fixture for opt-in material depth offset. Positions are world-space.
use nova3d::math::{Vec2, Vec3};
use nova3d::mesh::{Mesh, Vertex};
use nova3d::texture::FilterMode;
use nova3d::{Camera, Color, Light, Material, Object, Scene, Texture};

fn triangle(points: [(f32, f32); 3], material: Material, dx: f32, offset: f32) -> Object {
    let vertices = points.map(|(x, y)| {
        let x = x + dx;
        Vertex::new(
            Vec3::new(x, y, 0.30 * x + 0.18 * y + offset),
            Vec3::new(-0.30, -0.18, 1.).normalize(),
            Vec2::new((x + 2.5) / 5.0, (y + 2.0) / 4.0),
        )
    });
    Object::new(Mesh::new(vertices.to_vec(), vec![0, 1, 2]), material)
}
pub fn scene(frame: usize, bias: f32, foreground: bool) -> (Scene, Camera) {
    let mut s = Scene::new();
    s.background = Color::rgb(0.08, 0.11, 0.14);
    s.add_light(Light::ambient(Color::WHITE, 1.));
    let red = triangle(
        [(-2.1, -1.6), (2.2, -1.2), (-1.8, 1.7)],
        Material::matte(Color::RED),
        0.,
        0.,
    );
    let mut checker = Material::pixel_art(Texture::checker(64, 8, Color::BLUE, Color::CYAN));
    checker.filter = FilterMode::Bilinear;
    checker.depth_bias = bias;
    let blue = triangle(
        [(-1.8, -1.4), (2.1, -1.), (-1.45, 1.6)],
        checker,
        -0.35 + frame as f32 * 0.7 / 23.,
        0.,
    );
    s.objects = vec![red, blue];
    if foreground {
        s.objects.push(triangle(
            [(-0.7, -0.65), (0.25, -0.55), (-0.45, 0.35)],
            Material::matte(Color::GREEN),
            0.,
            0.08,
        ));
    }
    let camera = Camera::new(
        Vec3::new(0., 0., 6.),
        Vec3::ZERO,
        50f32.to_radians(),
        320. / 240.,
    );
    (s, camera)
}
