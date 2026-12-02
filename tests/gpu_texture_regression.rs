//! Offscreen tests need a working wgpu adapter. Run explicitly:
//! cargo test --features gpu --test gpu_texture_regression -- --ignored --test-threads=1
#![cfg(feature = "gpu")]
use nova3d::gpu_backend::GpuBackend;
use nova3d::math::Vec3;
use nova3d::{
    primitives, Backend, Camera, Color, Light, Material, Object, Scene, Texture, Transform,
};
const W: u32 = 96;
const H: u32 = 64;
fn camera() -> Camera {
    Camera::new(
        Vec3::new(0.0, 0.0, 5.0),
        Vec3::ZERO,
        60f32.to_radians(),
        W as f32 / H as f32,
    )
}
fn object(x: f32, color: Color) -> Object {
    Object::new(
        primitives::cube(1.0),
        Material::textured(Texture::solid(color, 2, 2)),
    )
    .with_transform(&Transform::at(Vec3::new(x, 0.0, 0.0)))
}
fn scene() -> Scene {
    let mut s = Scene::new();
    s.add_light(Light::ambient(Color::WHITE, 1.0));
    s
}
fn count(fb: &nova3d::Framebuffer) -> (usize, usize) {
    let mut red = 0;
    let mut blue = 0;
    for p in &fb.pixels {
        let [r, _, b, _] = p.color;
        if r > 80 && r > b.saturating_add(40) {
            red += 1;
        }
        if b > 80 && b > r.saturating_add(40) {
            blue += 1;
        }
    }
    (red, blue)
}
#[test]
#[ignore = "requires a real or software wgpu adapter"]
fn different_same_size_textures_are_not_merged() {
    let gpu = GpuBackend::new(W, H).expect("no usable GPU adapter");
    eprintln!("adapter: {}", gpu.adapter_info);
    let mut s = scene();
    s.add_object(object(-0.8, Color::RED));
    s.add_object(object(0.8, Color::BLUE));
    let (r, b) = count(&gpu.render_scene(&s, &camera()));
    assert!(
        r > 20 && b > 20,
        "expected red and blue objects, got red={r}, blue={b}"
    );
}
#[test]
#[ignore = "requires a real or software wgpu adapter"]
fn replacing_or_mutating_texture_is_visible_without_manual_clear() {
    let gpu = GpuBackend::new(W, H).expect("no usable GPU adapter");
    eprintln!("adapter: {}", gpu.adapter_info);
    let mut s = scene();
    s.add_object(object(0.0, Color::RED));
    let (r, b) = count(&gpu.render_scene(&s, &camera()));
    assert!(r > 20 && b == 0, "initial red {r}, blue {b}");
    s.objects[0].material.diffuse_texture = Some(Texture::solid(Color::BLUE, 2, 2));
    let (r, b) = count(&gpu.render_scene(&s, &camera()));
    assert!(b > 20 && r == 0, "after replacement red {r}, blue {b}");
    s.objects[0]
        .material
        .diffuse_texture
        .as_mut()
        .unwrap()
        .pixels_mut()
        .fill([255, 0, 0, 255]);
    let (r, b) = count(&gpu.render_scene(&s, &camera()));
    assert!(
        r > 20 && b == 0,
        "after in-place mutation red {r}, blue {b}"
    );
}
#[test]
#[ignore = "requires a real or software wgpu adapter"]
fn swapping_objects_with_equal_size_textures_updates_cache() {
    let gpu = GpuBackend::new(W, H).expect("no usable GPU adapter");
    let mut s = scene();
    s.add_object(object(-0.8, Color::RED));
    s.add_object(object(0.8, Color::BLUE));
    let before = gpu.render_scene(&s, &camera());
    let (r, b) = count(&before);
    assert!(
        r > 20 && b > 20,
        "both materials should be visible before swap"
    );
    s.objects.swap(0, 1);
    let after = gpu.render_scene(&s, &camera());
    let (r, b) = count(&after);
    assert!(
        r > 20 && b > 20,
        "both materials should remain visible after swap"
    );
    assert_eq!(
        before.hash(),
        after.hash(),
        "reordering scene objects should preserve visible output"
    );
}

#[test]
#[ignore = "requires a real or software wgpu adapter"]
fn static_geometry_uses_updated_texture() {
    let gpu = GpuBackend::new(W, H).expect("no usable GPU adapter");
    let mut s = scene();
    s.add_object(object(0.0, Color::RED));
    gpu.set_static_scene(&s, 1);
    let (r, b) = count(&gpu.render_scene(&s, &camera()));
    assert!(r > 20 && b == 0);
    s.objects[0]
        .material
        .diffuse_texture
        .as_mut()
        .unwrap()
        .pixels_mut()
        .fill([0, 0, 255, 255]);
    let (r, b) = count(&gpu.render_scene(&s, &camera()));
    assert!(b > 20 && r == 0, "static texture: red {r}, blue {b}");
}

#[test]
#[ignore = "requires a real or software wgpu adapter"]
fn cache_handles_fallback_and_removed_objects() {
    let gpu = GpuBackend::new(W, H).expect("no usable GPU adapter");
    let mut s = scene();
    s.add_object(object(-0.8, Color::RED));
    s.add_object(object(0.8, Color::BLUE));
    let original = gpu.render_scene(&s, &camera());
    assert_eq!(gpu.texture_cache_count(), 2);
    s.objects[0].material.diffuse_texture = None;
    let (r, b) = count(&gpu.render_scene(&s, &camera()));
    assert!(r == 0 && b > 20, "untextured fallback: red {r}, blue {b}");
    s.objects[0].material.diffuse_texture = Some(Texture::solid(Color::RED, 2, 2));
    assert_eq!(gpu.render_scene(&s, &camera()).hash(), original.hash());
    s.objects.clear();
    gpu.render_scene(&s, &camera());
    assert_eq!(gpu.texture_cache_count(), 0);
}

#[test]
#[ignore = "requires a real or software wgpu adapter"]
fn equal_texture_clones_batch_but_different_pixels_do_not() {
    let gpu = GpuBackend::new(W, H).expect("no usable GPU adapter");
    let mut s = scene();
    let shared = Texture::solid(Color::RED, 2, 2);
    for x in [-1.0, 0.0, 1.0] {
        s.add_object(
            Object::new(primitives::cube(1.0), Material::textured(shared.clone()))
                .with_transform(&Transform::at(Vec3::new(x, 0.0, 0.0))),
        );
    }
    gpu.render_scene(&s, &camera());
    assert_eq!(gpu.draw_calls(), 1, "identical texture data can batch");
    s.objects[1].material.diffuse_texture = Some(Texture::solid(Color::BLUE, 2, 2));
    let (r, b) = count(&gpu.render_scene(&s, &camera()));
    assert!(r > 20 && b > 20);
    assert_eq!(
        gpu.draw_calls(),
        3,
        "different adjacent bindings must not batch"
    );
}

#[test]
#[ignore = "requires a real or software wgpu adapter"]
fn shared_textures_upload_once_across_filters_and_nonadjacent_draws() {
    use nova3d::texture::FilterMode;
    let gpu = GpuBackend::new(W, H).expect("no usable GPU adapter");
    let mut s = scene();
    let shared = Texture::solid(Color::RED, 2, 2);
    let mut nearest = Material::textured(shared.clone());
    nearest.filter = FilterMode::Nearest;
    let mats = [
        nearest,
        Material::textured(Texture::solid(Color::BLUE, 2, 2)),
        Material::textured(shared.clone()),
    ];
    for (x, mat) in [-1.0, 0.0, 1.0].into_iter().zip(mats) {
        s.add_object(
            Object::new(primitives::cube(0.65), mat)
                .with_transform(&Transform::at(Vec3::new(x, 0.0, 0.0))),
        );
    }
    let first = gpu.render_scene(&s, &camera());
    assert_eq!(
        (
            gpu.texture_resource_count(),
            gpu.texture_cache_count(),
            gpu.texture_upload_count()
        ),
        (2, 3, 2)
    );
    assert_eq!(gpu.render_scene(&s, &camera()).hash(), first.hash());
    assert_eq!(
        gpu.texture_upload_count(),
        2,
        "unchanged versions must not upload again"
    );
    s.objects[0]
        .material
        .diffuse_texture
        .as_mut()
        .unwrap()
        .pixels_mut()
        .fill([0, 255, 0, 255]);
    let modified = gpu.render_scene(&s, &camera());
    let (r, b) = count(&modified);
    assert!(
        r > 10 && b > 10,
        "unedited red clone and blue object must survive"
    );
    assert_ne!(modified.hash(), first.hash());
    assert_eq!(
        (gpu.texture_resource_count(), gpu.texture_upload_count()),
        (3, 3)
    );
    assert_eq!(shared.pixels()[0], [255, 0, 0, 255]);
    gpu.render_scene(&s, &camera());
    assert_eq!(gpu.texture_upload_count(), 3);
    s.objects.clear();
    gpu.render_scene(&s, &camera());
    assert_eq!(
        (gpu.texture_resource_count(), gpu.texture_cache_count()),
        (0, 0)
    );
}
