//! Hashes for comparing versions on the same machine; no cross-platform golden.
use nova3d::math::{Mat4, Vec3};
use nova3d::{
    primitives, Backend, Camera, Color, Light, Material, Object, RenderMode, Scene, ShadeMode,
    SoftwareBackend, Texture, Transform,
};

#[test]
fn cpu_modes_and_clipping_hashes() {
    let mut scene = Scene::new();
    scene.add_light(Light::ambient(Color::WHITE, 0.8));
    let mut material = Material::textured(Texture::checker(32, 8, Color::RED, Color::BLUE));
    material.shade_mode = ShadeMode::Gouraud;
    scene.add_object(
        Object::new(primitives::cube(1.0), material)
            .with_transform(&Transform::at(Vec3::new(0.0, 0.0, 1.3))),
    );
    scene.add_object(
        Object::new(
            primitives::cube(2.0),
            Material::matte(Color::rgb(0.3, 0.8, 0.3)),
        )
        .with_transform(&Transform::at(Vec3::new(2.0, 0.0, 0.0))),
    );
    let camera = Camera::new(
        Vec3::new(0.0, 0.0, 2.0),
        Vec3::ZERO,
        60f32.to_radians(),
        4.0 / 3.0,
    );
    let mut unshadowed = None;
    for (name, mode, shadow, scale) in [
        ("shaded", RenderMode::Shaded, false, 1),
        ("shaded_shadow", RenderMode::Shaded, true, 1),
        ("depth", RenderMode::Depth, false, 1),
        ("normal", RenderMode::Normals, false, 1),
        ("msaa", RenderMode::Shaded, false, 2),
    ] {
        let mut r = SoftwareBackend::new(160, 120);
        r.mode = mode;
        r.msaa = scale;
        if shadow {
            r.shadow_map = Some(vec![0.0; 16]);
            r.shadow_width = 4;
            r.shadow_height = 4;
            r.shadow_vp = Some(Mat4::scaling_vec(Vec3::new(0.2, 0.2, 0.2)));
        }
        let frame = r.render_scene(&scene, &camera);
        println!("case={name} hash={:016x}", frame.hash());
        if name == "shaded" {
            unshadowed = Some(frame.hash());
        }
        if name == "shaded_shadow" {
            assert_ne!(
                unshadowed,
                Some(frame.hash()),
                "shadow case must visibly differ"
            );
        }
        assert_eq!(frame.pixels.len(), 160 * 120);
    }
}
