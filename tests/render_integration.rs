//! End-to-end render integration: showcase scene, OBJ asset, and ECS->render.

use nova3d::math::{Mat4, Vec3};
use nova3d::showcase::showcase_scene;
use nova3d::world_render::scene_from_world;
use nova3d::{obj, primitives, Camera, Color, Light, Material, Renderer, SceneObject, World};
use std::collections::HashSet;

/// Count distinct colors after quantizing each channel to `step` buckets.
fn unique_colors(fb: &nova3d::Framebuffer, step: u8) -> usize {
    let mut set = HashSet::new();
    for p in &fb.pixels {
        set.insert((p.color[0] / step, p.color[1] / step, p.color[2] / step));
    }
    set.len()
}

#[test]
fn showcase_renders_non_blank_and_varied() {
    let (scene, camera) = showcase_scene(4.0 / 3.0);
    let bg = scene.background.clamp().to_rgba_bytes();
    let renderer = Renderer::new(320, 240);
    let fb = renderer.render(&scene, &camera);

    assert!(
        fb.background_fraction(bg) < 0.95,
        "frame is essentially blank"
    );
    assert!(
        unique_colors(&fb, 16) > 24,
        "frame lacks color variety ({} buckets)",
        unique_colors(&fb, 16)
    );
}

#[test]
fn renders_into_correct_dimensions() {
    let (scene, camera) = showcase_scene(4.0 / 3.0);
    let renderer = Renderer::new(256, 192);
    let fb = renderer.render(&scene, &camera);
    assert_eq!(fb.width, 256);
    assert_eq!(fb.height, 192);
    assert_eq!(fb.pixels.len(), 256 * 192);
}

#[test]
fn obj_test_asset_loads_and_is_a_cube() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let path = format!("{manifest}/assets/test_cube.obj");
    let mesh = obj::load(&path).expect("test_cube.obj must be present");
    assert_eq!(mesh.triangle_count(), 12, "cube = 6 quads = 12 triangles");
    assert_eq!(mesh.vertices.len(), 24);
}

#[test]
fn render_world_from_ecs_entities() {
    let mut world = World::new();
    world.spawn_one(SceneObject::new(
        primitives::sphere(1.0, 24, 16),
        Material::shiny(Color::RED, 32.0),
    ));
    world.spawn_one(
        SceneObject::new(primitives::cube(1.0), Material::matte(Color::BLUE))
            .with_transform(Mat4::translation(Vec3::new(2.5, 0.0, 0.0))),
    );

    // `scene_from_world` collects entities; we add lights ourselves here.
    let mut scene = scene_from_world(&world);
    scene.add_light(Light::ambient(Color::WHITE, 0.35));
    scene.add_light(Light::directional(
        Vec3::new(0.0, -1.0, -0.4),
        Color::WHITE,
        0.9,
    ));

    let camera = Camera::new(
        Vec3::new(0.0, 0.0, 6.0),
        Vec3::ZERO,
        60.0_f32.to_radians(),
        4.0 / 3.0,
    );
    let renderer = Renderer::new(240, 180);
    let fb = renderer.render(&scene, &camera);

    // Default scene background is pure black.
    assert!(
        fb.background_fraction([0, 0, 0, 255]) < 0.98,
        "expected at least one rendered object, frame is all black"
    );
}
