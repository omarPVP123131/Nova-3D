//! Run explicitly on a working physical or software wgpu adapter:
//! cargo test --features gpu --test gpu_mipmap_regression -- --ignored --test-threads=1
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
fn scene_with_texture(texture: Texture) -> Scene {
    let mut scene = Scene::new();
    scene.add_light(Light::ambient(Color::WHITE, 1.0));
    let mut material = Material::textured(texture);
    material.specular = Color::BLACK;
    scene.add_object(Object::new(primitives::cube(1.0), material));
    scene
}
fn deviation(frame: &nova3d::Framebuffer) -> f64 {
    let mut sum = 0.0;
    for y in 27..37 {
        for x in 43..53 {
            let red = frame.pixels[y * W as usize + x].color[0] as f64;
            sum += (red - 128.0).abs();
        }
    }
    sum / 100.0
}
#[test]
#[ignore = "requires a real or software wgpu adapter"]
fn mipmaps_reduce_checker_minification_and_toggling_refreshes_cache() {
    let gpu = GpuBackend::new(W, H).expect("no usable wgpu adapter");
    eprintln!("adapter: {}", gpu.adapter_info);
    let mut scene = scene_with_texture(Texture::checker(128, 128, Color::BLACK, Color::WHITE));
    assert!(!gpu.mipmaps_enabled());
    let no_mips = gpu.render_scene(&scene, &camera());
    assert_eq!(gpu.texture_upload_count(), 1);
    gpu.set_mipmaps_enabled(true);
    assert_eq!(gpu.texture_resource_count(), 0);
    let with_mips = gpu.render_scene(&scene, &camera());
    assert_eq!(gpu.texture_upload_count(), 2);
    let a = deviation(&no_mips);
    let b = deviation(&with_mips);
    eprintln!("center deviation from gray: off={a:.2}, on={b:.2}");
    assert!(
        b < a * 0.5 && b < 5.0,
        "mipmaps should converge to gray: off={a}, on={b}"
    );
    gpu.set_mipmaps_enabled(true); // idempotent, no cache clear
    gpu.render_scene(&scene, &camera());
    assert_eq!(gpu.texture_upload_count(), 2);
    gpu.clear_texture_cache();
    assert!(gpu.mipmaps_enabled(), "clear should preserve setting");
    gpu.render_scene(&scene, &camera());
    assert_eq!(gpu.texture_upload_count(), 3);
    gpu.set_mipmaps_enabled(false);
    let restored = gpu.render_scene(&scene, &camera());
    assert_eq!(gpu.texture_upload_count(), 4);
    assert_eq!(
        restored.hash(),
        no_mips.hash(),
        "disabling restores baseline"
    );
    gpu.set_mipmaps_enabled(true);
    gpu.render_scene(&scene, &camera());
    assert_eq!(gpu.texture_upload_count(), 5);
    scene.objects[0]
        .material
        .diffuse_texture
        .as_mut()
        .unwrap()
        .pixels_mut()
        .fill([0, 0, 255, 255]);
    let edited = gpu.render_scene(&scene, &camera());
    let pixel = edited.pixels[(H / 2 * W + W / 2) as usize].color;
    assert!(
        pixel[2] > pixel[0].saturating_add(80),
        "edited texture should be blue: {pixel:?}"
    );
    assert_eq!(
        gpu.texture_upload_count(),
        6,
        "editing regenerates mips for the new version"
    );
    scene.objects[0].material.filter = nova3d::texture::FilterMode::Nearest;
    gpu.render_scene(&scene, &camera());
    assert_eq!(
        gpu.texture_upload_count(),
        6,
        "switching filters reuses the GPU texture"
    );
}

#[test]
#[ignore = "requires a real or software wgpu adapter"]
fn non_power_of_two_and_one_pixel_wide_upload_all_levels() {
    let gpu = GpuBackend::new(W, H).expect("no usable wgpu adapter");
    gpu.set_mipmaps_enabled(true);
    let mut scene = Scene::new();
    scene.add_light(Light::ambient(Color::WHITE, 1.0));
    for (i, (w, h)) in [(1, 8), (8, 1), (3, 7)].into_iter().enumerate() {
        let texture = Texture::solid(Color::RED, w, h);
        scene.add_object(
            Object::new(primitives::cube(0.5), Material::textured(texture))
                .with_transform(&Transform::at(Vec3::new(i as f32 - 1.0, 0.0, 0.0))),
        );
    }
    let frame = gpu.render_scene(&scene, &camera());
    let red = frame
        .pixels
        .iter()
        .filter(|p| p.color[0] > 80 && p.color[1] < 50 && p.color[2] < 50)
        .count();
    assert!(red > 10, "expected visible red pixels, got {red}");
    assert_eq!(gpu.texture_upload_count(), 3);
    gpu.render_scene(&scene, &camera());
    assert_eq!(gpu.texture_upload_count(), 3);
}
