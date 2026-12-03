//! Deterministic isolated texture probes: one triangle, no overlaps/shadows.
use nova3d::math::{Quat, Vec2, Vec3};
use nova3d::mesh::{Mesh, Vertex};
use nova3d::texture::FilterMode;
use nova3d::{Camera, Color, Light, Material, Object, Scene, Texture, Transform};

pub const W: u32 = 256;
pub const H: u32 = 192;
pub const FRAMES: usize = 24;
pub const CASES: [&str; 4] = ["traslacion", "giro", "distancia", "uv_repetida"];
pub fn texture(case: &str) -> Texture {
    match case {
        "distancia" => Texture::checker(128, 128, Color::BLACK, Color::WHITE),
        "uv_repetida" => {
            // Irregular non-square texture; tests negative and repeated UVs.
            let (w, h) = (127, 79);
            let data = (0..w * h)
                .map(|i| {
                    let (x, y) = (i % w, i / w);
                    if ((x / 5) + (y / 7)) % 2 == 0 {
                        [245, 55, 20, 255]
                    } else {
                        [25, 190, 235, 255]
                    }
                })
                .collect();
            Texture::new(w, h, data)
        }
        _ => Texture::checker(
            64,
            8,
            Color::rgb(0.95, 0.15, 0.10),
            Color::rgb(1.0, 0.9, 0.2),
        ),
    }
}
pub fn scene(case: &str, frame: usize, filter: FilterMode, texture: &Texture) -> (Scene, Camera) {
    assert!(CASES.contains(&case) && frame < FRAMES);
    let t = frame as f32 / (FRAMES - 1) as f32;
    let uv_shift = if case == "uv_repetida" {
        -0.75 + 1.5 * t
    } else {
        0.0
    };
    let uv_scale = if case == "uv_repetida" { 3.0 } else { 1.0 };
    let vertices = [
        (-1.9, -1.4, 0., 0.),
        (1.9, -1.4, 1., 0.),
        (-0.1, 1.7, 0.5, 1.),
    ]
    .map(|(x, y, u, v)| {
        Vertex::new(
            Vec3::new(x, y, 0.),
            Vec3::new(0., 0., 1.),
            Vec2::new(u * uv_scale + uv_shift, v * uv_scale + uv_shift),
        )
    });
    let mesh = Mesh::new(vertices.to_vec(), vec![0, 1, 2]);
    let (position, angle) = match case {
        "traslacion" => (Vec3::new(-0.55 + 1.1 * t, 0., 0.), 0.),
        "giro" => (Vec3::new(0., 0., 0.), -0.9 + 1.8 * t),
        "distancia" => (Vec3::new(0., 0., 1.0 - 5.0 * t), 0.35),
        "uv_repetida" => (Vec3::ZERO, 0.50),
        _ => unreachable!(),
    };
    let mut material = Material::pixel_art(texture.clone());
    material.filter = filter;
    let object = Object::new(mesh, material).with_transform(
        &Transform::at(position).with_rotation(Quat::from_axis_angle(Vec3::new(0., 1., 0.), angle)),
    );
    let mut scene = Scene::new();
    scene.background = Color::BLACK;
    scene.add_light(Light::ambient(Color::WHITE, 1.));
    scene.objects.push(object);
    let camera = Camera::new(
        Vec3::new(0., 0., 6.),
        Vec3::ZERO,
        50f32.to_radians(),
        W as f32 / H as f32,
    );
    (scene, camera)
}
