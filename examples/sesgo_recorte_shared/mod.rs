//! Fixed-camera planes crossing near/far clip boundaries in NDC depth.
use nova3d::fog::FogSettings;
use nova3d::math::{Vec2, Vec3};
use nova3d::mesh::{Mesh, Vertex};
use nova3d::{Camera, Color, Light, Material, Object, Scene, Texture};
pub const W: u32 = 256;
pub const H: u32 = 192;
pub const FRAMES: usize = 24;
#[allow(dead_code)] // Some CPU-only tests do not iterate the bias set.
pub const BIASES: [f32; 3] = [-0.001, 0.0, 0.001];

pub fn camera(orthographic: bool) -> Camera {
    let p = Vec3::ZERO;
    let t = Vec3::new(0., 0., -1.);
    if orthographic {
        Camera::orthographic(p, t, 2.8, 2.1, 2., 8.)
    } else {
        let mut c = Camera::new(p, t, 50f32.to_radians(), W as f32 / H as f32);
        c.near = 2.;
        c.far = 8.;
        c
    }
}
pub fn fog(enabled: bool) -> FogSettings {
    FogSettings {
        enabled,
        color: Color::rgb(0.18, 0.26, 0.42),
        start: 0.,
        end: 10.,
        opacity: 0.7,
    }
}
/// Geometry uses view coordinates constructed from desired window depths.
/// UVs and XY projected positions do not depend on the chosen bias.
pub fn scene(orthographic: bool, far: bool, frame: usize, bias: f32) -> (Scene, Camera) {
    assert!(frame < FRAMES);
    let c = camera(orthographic);
    let time = frame as f32 / (FRAMES - 1) as f32;
    let center = if far { 1.0 } else { 0.0 };
    let sweep = -0.0012 + 0.0024 * time;
    let coords = [
        (-0.74, -0.65, -1.0, 0.0, 0.0),
        (0.74, -0.65, 1.0, 1.0, 0.0),
        (0.0, 0.76, 0.0, 0.5, 1.0),
    ];
    let vertices = coords.map(|(x, y, slope, u, v)| {
        let depth = center + sweep + 0.0018 * slope;
        let d = if orthographic {
            c.near + depth * (c.far - c.near)
        } else {
            c.near * c.far / (c.far - depth * (c.far - c.near))
        };
        let (wx, wy) = if orthographic {
            (x * 2.8, y * 2.1)
        } else {
            let s = (c.fov * 0.5).tan();
            (x * d * s * c.aspect, y * d * s)
        };
        Vertex::new(
            Vec3::new(wx, wy, -d),
            Vec3::new(0., 0., 1.),
            Vec2::new(u, v),
        )
    });
    let mut mat = Material::pixel_art(Texture::checker(
        32,
        4,
        Color::rgb(1., 0.18, 0.08),
        Color::rgb(1., 0.8, 0.12),
    ));
    mat.depth_bias = bias;
    let mut s = Scene::new();
    s.background = Color::BLACK;
    s.add_light(Light::ambient(Color::WHITE, 1.));
    s.objects.push(Object::new(
        Mesh::new(vertices.to_vec(), vec![0, 1, 2]),
        mat,
    ));
    (s, c)
}
