//! Deterministic perspective fixtures. Not a GPU model.
use nova3d::math::{Vec2, Vec3};
use nova3d::mesh::{Mesh, Vertex};
use nova3d::{Camera, Color, Light, Material, Object, Scene};
pub const W: u32 = 97;
pub const H: u32 = 73;
pub fn camera() -> Camera {
    let mut c = Camera::new(
        Vec3::ZERO,
        Vec3::new(0., 0., -1.),
        std::f32::consts::FRAC_PI_2,
        W as f32 / H as f32,
    );
    c.near = 0.5;
    c.far = 30.;
    c
}
pub fn scene(objects: Vec<Object>) -> Scene {
    let mut s = Scene::new();
    s.background = Color::BLACK;
    s.add_light(Light::ambient(Color::WHITE, 1.));
    s.objects = objects;
    s
}
fn vertex(x: f32, y: f32, d: f32) -> Vertex {
    Vertex::new(
        Vec3::new(
            (2. * x / W as f32 - 1.) * d * W as f32 / H as f32,
            (1. - 2. * y / H as f32) * d,
            -d,
        ),
        Vec3::new(0., 0., 1.),
        Vec2::ZERO,
    )
}
/// Quad is planar: inverse distance varies linearly with screen x. Two corners
/// lie before the near plane, while the other two remain visible.
pub fn pair(left: f32, right: f32, off: f32, diagonal: bool, reverse: bool) -> [Object; 2] {
    let x0 = 8.5 + off;
    let x1 = 88.5 + off;
    let v = [
        vertex(x0, 8.5, left),
        vertex(x1, 8.5, right),
        vertex(x1, 64.5, right),
        vertex(x0, 64.5, left),
    ];
    let ids = if diagonal {
        [[0, 1, 3], [1, 2, 3]]
    } else {
        [[0, 1, 2], [0, 2, 3]]
    };
    std::array::from_fn(|i| {
        let mut a = ids[i];
        if reverse {
            a.swap(1, 2);
        }
        Object::new(
            Mesh::new(a.map(|j| v[j]).to_vec(), vec![0, 1, 2]),
            Material::matte(if i == 0 { Color::RED } else { Color::BLUE }),
        )
    })
}
/// More than two pixels away from all perimeter/clip boundaries; interpolation
/// of reciprocal distance is linear in screen coordinates for this planar quad.
pub fn safe(x: usize, y: usize, left: f32, right: f32, off: f32) -> bool {
    let x = x as f32 + 0.5;
    let y = y as f32 + 0.5;
    let x0 = 8.5 + off;
    let x1 = 88.5 + off;
    let t = (x - x0) / (x1 - x0);
    let inv = (1. - t) / left + t / right;
    let slope = (1. / right - 1. / left) / (x1 - x0);
    x > x0 + 2. && x < x1 - 2. && y > 10.5 && y < 62.5 && inv < 2. - 2. * slope.abs()
}
pub fn tiny(size: f32, off: f32, reverse: bool) -> Object {
    let x = 48.5 + off;
    let y = 36.5 + off;
    let v = [
        vertex(x - size, y - size, 2.),
        vertex(x + size, y - size, 2.),
        vertex(x, y + size, 2.),
    ];
    let ids = if reverse { [0, 2, 1] } else { [0, 1, 2] };
    Object::new(
        Mesh::new(ids.map(|i| v[i]).to_vec(), vec![0, 1, 2]),
        Material::matte(Color::WHITE),
    )
}
