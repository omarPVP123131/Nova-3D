//! Independent moving 3D triangles on two nearly coplanar planes.
#![allow(dead_code)]
use nova3d::math::{Vec2, Vec3};
use nova3d::mesh::{Mesh, Vertex};
use nova3d::{Camera, Color, Light, Material, Object, Scene};
pub const W: u32 = 192;
pub const H: u32 = 144;
pub fn scene(slope: usize, frame: usize, separation: f32, ortho: bool) -> (Scene, Camera) {
    assert!(slope < 3 && frame < 8);
    let (sx, sy) = [(0.30, 0.18), (-0.42, 0.31), (0.05, -0.55)][slope];
    let normal = Vec3::new(-sx, -sy, 1.).normalize();
    let motion = -0.35 + frame as f32 * 0.70 / 7.;
    let make = |pts: [(f32, f32); 3], dx: f32, z: f32, col: Color| {
        let v = pts.map(|(x, y)| {
            let x = x + dx;
            Vertex::new(Vec3::new(x, y, sx * x + sy * y + z), normal, Vec2::ZERO)
        });
        Object::new(Mesh::new(v.to_vec(), vec![0, 1, 2]), Material::matte(col))
    };
    let mut s = Scene::new();
    s.background = Color::rgb(0.08, 0.11, 0.14);
    s.add_light(Light::ambient(Color::WHITE, 1.));
    let red = make([(-2.1, -1.6), (2.2, -1.2), (-1.8, 1.7)], 0., 0., Color::RED);
    let blue = make(
        [(-1.8, -1.4), (2.1, -1.), (-1.45, 1.6)],
        motion,
        separation,
        Color::BLUE,
    );
    s.objects = vec![red, blue];
    let p = Vec3::new(0., 0., 6.);
    let target = Vec3::ZERO;
    let mut cam = if ortho {
        Camera::orthographic(p, target, 3.2, 2.4, 0.1, 100.)
    } else {
        Camera::new(p, target, 50f32.to_radians(), W as f32 / H as f32)
    };
    cam.near = 0.1;
    cam.far = 100.;
    (s, cam)
}
