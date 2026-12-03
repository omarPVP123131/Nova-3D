//! Explicitly run with a working adapter: cargo test --features gpu --test gpu_lote_validado -- --ignored --test-threads=1 --nocapture
#![cfg(feature = "gpu")]
#[path = "../examples/sombras_multiples_shared/mod.rs"]
mod fixture;
use nova3d::gpu_backend::GpuBackend;
use nova3d::math::Vec3;
use nova3d::{
    primitives, Backend, Camera, Color, Light, Material, Object, Scene, Texture, Transform,
};

fn scene() -> (Scene, Camera) {
    let mut s = Scene::new();
    s.add_light(Light::ambient(Color::WHITE, 1.));
    let mut material = Material::textured(Texture::checker(32, 4, Color::RED, Color::YELLOW));
    material.specular = Color::BLACK;
    for x in [-1.2, 0., 1.2] {
        s.add_object(
            Object::new(primitives::cube(0.9), material.clone())
                .with_transform(&Transform::at(Vec3::new(x, 0., 0.))),
        );
    }
    (
        s,
        Camera::new(Vec3::new(0., 0., 5.), Vec3::ZERO, 60f32.to_radians(), 1.5),
    )
}
fn same(a: &GpuBackend, b: &GpuBackend, s: &Scene, c: &Camera) {
    assert_eq!(
        a.render_scene(s, c).hash(),
        b.render_scene(s, c).hash(),
        "checked batch must match freshly built GPU geometry"
    );
}
#[test]
#[ignore = "requires a real or software wgpu adapter"]
fn checked_batch_detects_edits_and_safe_count_changes() {
    let (mut s, c) = scene();
    let cached = GpuBackend::new(96, 64).unwrap();
    let direct = GpuBackend::new(96, 64).unwrap();
    eprintln!("adapter: {}", cached.adapter_info);
    cached.set_validated_static_scene(&s, 2);
    assert_eq!(cached.static_batch_build_count(), 1);
    same(&cached, &direct, &s, &c);
    same(&cached, &direct, &s, &c);
    assert_eq!(cached.static_batch_build_count(), 1);
    s.objects[2].transform.m[3] += 0.2; // dynamic suffix, no static rebuild
    same(&cached, &direct, &s, &c);
    assert_eq!(cached.static_batch_build_count(), 1);
    // Texture and filter have independent GPU bindings, not baked mesh data.
    s.objects[0]
        .material
        .diffuse_texture
        .as_mut()
        .unwrap()
        .pixels_mut()
        .fill([0, 0, 255, 255]);
    s.objects[0].material.filter = nova3d::texture::FilterMode::Nearest;
    same(&cached, &direct, &s, &c);
    assert_eq!(cached.static_batch_build_count(), 1);
    let mut n = 1;
    macro_rules! changed {
        ($e:expr) => {{
            $e;
            same(&cached, &direct, &s, &c);
            n += 1;
            assert_eq!(cached.static_batch_build_count(), n);
        }};
    }
    changed!(s.objects[0].transform.m[3] += 0.2);
    changed!(s.objects[0].mesh.vertices[0].position.x += 0.13);
    changed!(s.objects[0].mesh.vertices[1].normal.x += 0.2);
    changed!(s.objects[0].mesh.vertices[2].uv.x += 0.15);
    changed!(s.objects[0].mesh.indices.swap(0, 1));
    changed!(s.objects[0].material.albedo.g = 0.5);
    changed!(s.objects[0].material.specular.r = 0.4);
    changed!(s.objects[0].material.shininess = 12.);
    changed!(s.objects.swap(0, 1));
    changed!(s.objects.remove(0));
    changed!(s.objects.remove(0)); // now fewer than original prefix
    changed!(s.objects.clear());
    let (fresh, _) = scene();
    changed!(s.objects = fresh.objects);
    cached.clear_static_batch();
    same(&cached, &direct, &s, &c);
    // Overlarge counts are clamped; legacy mode falls back safely on shrink.
    cached.set_static_scene(&s, 99);
    s.objects.truncate(1);
    same(&cached, &direct, &s, &c);
    cached.set_validated_static_scene(&s, usize::MAX);
    same(&cached, &direct, &s, &c);
}

#[test]
#[ignore = "requires a real or software wgpu adapter"]
fn checked_batch_refreshes_before_cached_shadows_and_not_on_next_frame() {
    let (mut scene, camera) = fixture::scene();
    let specs = fixture::specs(&mut scene, 0.);
    let cached = GpuBackend::new(128, 96).unwrap();
    let direct = GpuBackend::new(128, 96).unwrap();
    cached.set_validated_static_scene(&scene, scene.objects.len());
    assert_eq!(
        cached
            .update_per_light_shadow_maps_cached(&scene, &specs)
            .unwrap()
            .rendered,
        2
    );
    direct
        .render_per_light_shadow_maps_on_gpu(&scene, &specs)
        .unwrap();
    same(&cached, &direct, &scene, &camera);
    assert_eq!(
        cached
            .update_per_light_shadow_maps_cached(&scene, &specs)
            .unwrap()
            .reused,
        2
    );
    scene.objects[11].transform.m[3] += 0.7;
    assert_eq!(
        cached
            .update_per_light_shadow_maps_cached(&scene, &specs)
            .unwrap()
            .rendered,
        2
    );
    direct
        .render_per_light_shadow_maps_on_gpu(&scene, &specs)
        .unwrap();
    same(&cached, &direct, &scene, &camera);
    assert_eq!(
        cached
            .update_per_light_shadow_maps_cached(&scene, &specs)
            .unwrap()
            .reused,
        2
    );
    // Baked material edits rebuild static buffers; conservatively expire maps.
    scene.objects[11].material.albedo.r = 0.6;
    assert_eq!(
        cached
            .update_per_light_shadow_maps_cached(&scene, &specs)
            .unwrap()
            .rendered,
        2
    );
    direct
        .render_per_light_shadow_maps_on_gpu(&scene, &specs)
        .unwrap();
    same(&cached, &direct, &scene, &camera);
    assert_eq!(
        cached
            .update_per_light_shadow_maps_cached(&scene, &specs)
            .unwrap()
            .reused,
        2
    );
}
