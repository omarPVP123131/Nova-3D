//! Built-in showcase scene — shared by the demo binary and the test suite so
//! that visual regression tests render exactly what users see.

use nova3d_math::{radians, Quat, Vec3};
use nova3d_core::primitives;
use nova3d_core::texture::{FilterMode, Texture};
use crate::{Camera, Color, Light, Material, Object, Scene, Transform};

/// Textured ground, a shiny checker sphere, a glossy cube and a gold torus,
/// lit by ambient + sun + a warm point light. Fully deterministic (no RNG).
pub fn showcase_scene(aspect: f32) -> (Scene, Camera) {
    let mut scene = Scene::new();
    scene.background = Color::rgb(0.04, 0.05, 0.08);

    // Ground.
    let ground_tex = Texture::checker(
        256,
        16,
        Color::rgb(0.18, 0.18, 0.22),
        Color::rgb(0.55, 0.55, 0.6),
    );
    let mut ground_mat = Material::textured(ground_tex);
    ground_mat.shininess = 8.0;
    ground_mat.filter = FilterMode::Bilinear;
    scene.add_object(
        Object::new(primitives::plane(20.0, 20.0, 1, 1), ground_mat)
            .with_transform(&Transform::default()),
    );

    // Central shiny sphere with a colored checker.
    let sphere_tex = Texture::checker(
        256,
        10,
        Color::rgb(0.95, 0.35, 0.25),
        Color::rgb(0.95, 0.95, 0.95),
    );
    let sphere_mat = Material {
        diffuse_texture: Some(sphere_tex),
        specular: Color::WHITE,
        shininess: 96.0,
        ..Material::default()
    };
    scene.add_object(
        Object::new(primitives::sphere(1.4, 48, 32), sphere_mat)
            .with_transform(&Transform::at(Vec3::new(0.0, 1.4, 0.0))),
    );

    // A glossy cube.
    let cube_mat = Material::shiny(Color::rgb(0.25, 0.55, 0.95), 64.0);
    let cube_t = Transform::at(Vec3::new(-3.0, 1.1, 0.6))
        .with_rotation(Quat::from_euler(radians(25.0), radians(30.0), 0.0))
        .with_scale(Vec3::new(1.1, 1.1, 1.1));
    scene.add_object(Object::new(primitives::cube(1.1), cube_mat).with_transform(&cube_t));

    // A gold-ish torus.
    let torus_mat = Material {
        albedo: Color::rgb(0.9, 0.7, 0.25),
        specular: Color::WHITE,
        shininess: 128.0,
        ..Material::default()
    };
    let torus_t = Transform::at(Vec3::new(3.0, 1.2, -0.6)).with_rotation(Quat::from_axis_angle(
        Vec3::new(0.0, 0.0, 1.0),
        radians(75.0),
    ));
    scene.add_object(
        Object::new(primitives::torus(0.8, 0.3, 40, 20), torus_mat).with_transform(&torus_t),
    );

    // Lighting.
    scene.add_light(Light::ambient(Color::rgb(0.25, 0.27, 0.32), 0.6));
    scene.add_light(Light::directional(
        Vec3::new(0.4, -1.0, 0.35),
        Color::rgb(1.0, 0.96, 0.88),
        1.15,
    ));
    scene.add_light(Light::point(
        Vec3::new(-2.5, 4.0, 3.5),
        Color::rgb(1.0, 0.75, 0.4),
        2.2,
        14.0,
    ));

    let camera = Camera::orbital(
        Vec3::new(0.0, 0.9, 0.0),
        8.5,
        radians(35.0),
        0.42,
        radians(50.0),
        aspect,
    );
    (scene, camera)
}
