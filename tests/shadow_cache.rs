#[path = "../examples/sombras_multiples_shared/mod.rs"]
mod fixture;
use nova3d::light_shadows::{CpuShadowCache, LightShadowSpec, ShadowUpdateStats};
use nova3d::math::{radians, Mat4, Vec3};
use nova3d::{Camera, Light, Scene};
fn views(scene: &mut Scene, phase: f32) -> Vec<(LightShadowSpec, Camera)> {
    let specs = fixture::specs(scene, phase);
    specs
        .into_iter()
        .map(|spec| {
            let p = match scene.lights[spec.light_index] {
                Light::Point { position, .. } => position,
                _ => panic!(),
            };
            let mut cam = Camera::new(p, Vec3::new(0., 0.5, 0.), radians(112.), 1.);
            cam.near = 0.4;
            cam.far = 32.;
            (spec, cam)
        })
        .collect()
}
fn stats(a: usize, b: usize, c: usize) -> ShadowUpdateStats {
    ShadowUpdateStats {
        rendered: a,
        reused: b,
        allocated: c,
    }
}
fn assert_cpu_exact(c: &CpuShadowCache, s: &mut Scene, phase: f32) {
    let baseline = fixture::maps(s, phase);
    for (a, b) in c.maps().iter().zip(baseline.iter()) {
        assert_eq!(a.light_index, b.light_index);
        assert_eq!(a.depth, b.depth);
    }
}
#[test]
fn cpu_cache_reuses_updates_and_invalidates_exact_geometry() {
    let (mut s, _) = fixture::scene();
    let mut cache = CpuShadowCache::new();
    let mut v = views(&mut s, 0.);
    assert_eq!(cache.update(&s, &v).unwrap(), stats(2, 0, 2));
    assert_cpu_exact(&cache, &mut s, 0.);
    assert_eq!(cache.update(&s, &v).unwrap(), stats(0, 2, 0));
    v[0].0.bias = 0.02;
    v[0].0.pcf = 1;
    v[0].0.darkness = 0.5;
    assert_eq!(cache.update(&s, &v).unwrap(), stats(0, 2, 0));
    assert_eq!(cache.maps()[0].pcf, 1);
    s.objects[0].mesh.vertices[0].normal.x += 0.25;
    s.objects[0].mesh.vertices[0].uv.x += 0.1;
    assert_eq!(cache.update(&s, &v).unwrap(), stats(0, 2, 0));
    let depth_a = cache.maps()[0].depth.clone();
    let depth_b = cache.maps()[1].depth.clone();
    v = views(&mut s, 0.6);
    assert_eq!(cache.update(&s, &v).unwrap(), stats(1, 1, 1));
    assert_ne!(
        cache.maps()[0].depth,
        depth_a,
        "moving light must move its depth map"
    );
    assert_eq!(
        cache.maps()[1].depth,
        depth_b,
        "unmoved light's map must stay the same"
    );
    assert_cpu_exact(&cache, &mut s, 0.6);
    let depth_a = cache.maps()[0].depth.clone();
    let depth_b = cache.maps()[1].depth.clone();
    s.objects[3].transform = Mat4::translation(Vec3::new(0.5, 0.0, 0.));
    assert_eq!(cache.update(&s, &v).unwrap(), stats(2, 0, 2));
    assert_ne!(
        cache.maps()[0].depth,
        depth_a,
        "geometry must affect first map"
    );
    assert_ne!(
        cache.maps()[1].depth,
        depth_b,
        "geometry must affect second map"
    );
    assert_cpu_exact(&cache, &mut s, 0.6);
    s.objects[0].mesh.vertices[0].position.x += 0.07;
    assert_eq!(cache.update(&s, &v).unwrap(), stats(2, 0, 2));
    assert_cpu_exact(&cache, &mut s, 0.6);
    s.objects[0].mesh.indices.swap(0, 1);
    assert_eq!(cache.update(&s, &v).unwrap(), stats(2, 0, 2));
    assert_cpu_exact(&cache, &mut s, 0.6);
    let extra = s.objects[1].clone();
    s.objects.push(extra);
    assert_eq!(cache.update(&s, &v).unwrap(), stats(2, 0, 2));
    s.objects.pop();
    assert_eq!(cache.update(&s, &v).unwrap(), stats(2, 0, 2));
    v.swap(0, 1);
    assert_eq!(cache.update(&s, &v).unwrap(), stats(0, 2, 0));
    assert_eq!(cache.maps()[0].light_index, 2);
    assert_eq!(cache.update(&s, &v[..1]).unwrap(), stats(0, 1, 0));
    assert_eq!(cache.update(&s, &v).unwrap(), stats(1, 1, 1));
    v[0].0.width = 128;
    assert_eq!(cache.update(&s, &v).unwrap(), stats(1, 1, 1));
    {
        use nova3d::{Backend, RenderMode, SoftwareBackend};
        let mut fresh = SoftwareBackend::new(v[0].0.width, v[0].0.height);
        fresh.mode = RenderMode::Depth;
        let d: Vec<_> = fresh
            .render_scene(&s, &v[0].1)
            .pixels
            .iter()
            .map(|p| p.depth)
            .collect();
        assert_eq!(cache.maps()[0].depth, d);
    }
    let before = cache.maps()[0].depth.clone();
    let mut invalid = v.clone();
    invalid[0].0.width = 0;
    assert!(cache.update(&s, &invalid).is_err());
    assert_eq!(cache.maps()[0].depth, before);
    let mut mismatch = v.clone();
    mismatch[0].1.position.x += 1.;
    assert!(cache.update(&s, &mismatch).is_err());
    cache.clear();
    assert!(cache.maps().is_empty());
    assert_eq!(cache.update(&s, &v).unwrap(), stats(2, 0, 2));
}
#[cfg(feature = "gpu")]
#[test]
#[ignore = "requires wgpu adapter"]
fn gpu_cache_matches_forced_and_updates_only_affected_maps() {
    use nova3d::{gpu_backend::GpuBackend, retro_style::RetroSettings, texture::TextureQuality};
    let (mut scene, camera) = fixture::scene();
    let cached = GpuBackend::new(96, 72).unwrap();
    let forced = GpuBackend::new(96, 72).unwrap();
    eprintln!("adapter {}", cached.adapter_info);
    let q = TextureQuality {
        mipmaps: true,
        anisotropic_4x: false,
    };
    cached.set_texture_quality(q);
    forced.set_texture_quality(q);
    let compare = |scene: &Scene, specs: &[LightShadowSpec]| {
        forced
            .render_per_light_shadow_maps_on_gpu(scene, specs)
            .unwrap();
        let a =
            cached.render_with_effects(scene, &camera, RetroSettings::default(), fixture::fog());
        let b =
            forced.render_with_effects(scene, &camera, RetroSettings::default(), fixture::fog());
        assert_eq!(
            a.pixels.iter().map(|p| p.color).collect::<Vec<_>>(),
            b.pixels.iter().map(|p| p.color).collect::<Vec<_>>()
        );
    };
    let mut specs = fixture::specs(&mut scene, 0.);
    assert_eq!(
        cached
            .update_per_light_shadow_maps_cached(&scene, &specs)
            .unwrap(),
        stats(2, 0, 2)
    );
    compare(&scene, &specs);
    assert_eq!(
        cached
            .update_per_light_shadow_maps_cached(&scene, &specs)
            .unwrap(),
        stats(0, 2, 0)
    );
    compare(&scene, &specs);
    specs[0].bias = 0.02;
    specs[0].darkness = 0.5;
    specs[0].pcf = 1;
    assert_eq!(
        cached
            .update_per_light_shadow_maps_cached(&scene, &specs)
            .unwrap(),
        stats(0, 2, 0)
    );
    compare(&scene, &specs);
    specs = fixture::specs(&mut scene, 0.);
    cached
        .update_per_light_shadow_maps_cached(&scene, &specs)
        .unwrap();
    let before_move =
        cached.render_with_effects(&scene, &camera, RetroSettings::default(), fixture::fog());
    specs = fixture::specs(&mut scene, 0.7);
    assert_eq!(
        cached
            .update_per_light_shadow_maps_cached(&scene, &specs)
            .unwrap(),
        stats(1, 1, 0)
    );
    compare(&scene, &specs);
    let after_move =
        cached.render_with_effects(&scene, &camera, RetroSettings::default(), fixture::fog());
    let changed = before_move
        .pixels
        .iter()
        .zip(&after_move.pixels)
        .filter(|(a, b)| a.color != b.color)
        .count();
    assert!(
        changed > 30,
        "moving light should visibly update the cached render"
    );
    scene.objects[3].transform = Mat4::translation(Vec3::new(0.3, 0., 0.));
    assert_eq!(
        cached
            .update_per_light_shadow_maps_cached(&scene, &specs)
            .unwrap(),
        stats(2, 0, 0)
    );
    compare(&scene, &specs);
    scene.objects[0].mesh.vertices[0].position.x += 0.2;
    assert_eq!(
        cached
            .update_per_light_shadow_maps_cached(&scene, &specs)
            .unwrap(),
        stats(2, 0, 0)
    );
    compare(&scene, &specs);
    scene.objects[0].mesh.indices.swap(0, 1);
    assert_eq!(
        cached
            .update_per_light_shadow_maps_cached(&scene, &specs)
            .unwrap(),
        stats(2, 0, 0)
    );
    compare(&scene, &specs);
    let obj = scene.objects[1].clone();
    scene.objects.push(obj);
    assert_eq!(
        cached
            .update_per_light_shadow_maps_cached(&scene, &specs)
            .unwrap(),
        stats(2, 0, 0)
    );
    compare(&scene, &specs);
    scene.objects.pop();
    assert_eq!(
        cached
            .update_per_light_shadow_maps_cached(&scene, &specs)
            .unwrap(),
        stats(2, 0, 0)
    );
    specs.swap(0, 1);
    assert_eq!(
        cached
            .update_per_light_shadow_maps_cached(&scene, &specs)
            .unwrap(),
        stats(0, 2, 0)
    );
    compare(&scene, &specs);
    assert_eq!(
        cached
            .update_per_light_shadow_maps_cached(&scene, &specs[..1])
            .unwrap(),
        stats(0, 1, 0)
    );
    assert_eq!(
        cached
            .update_per_light_shadow_maps_cached(&scene, &specs)
            .unwrap(),
        stats(1, 1, 1)
    );
    compare(&scene, &specs);
    specs[0].width = 128;
    assert_eq!(
        cached
            .update_per_light_shadow_maps_cached(&scene, &specs)
            .unwrap(),
        stats(1, 1, 1)
    );
    compare(&scene, &specs);
    cached.set_static_scene(&scene, 2);
    forced.set_static_scene(&scene, 2);
    assert_eq!(
        cached
            .update_per_light_shadow_maps_cached(&scene, &specs)
            .unwrap(),
        stats(2, 0, 0)
    );
    compare(&scene, &specs);
    cached.set_static_scene(&scene, 2);
    forced.set_static_scene(&scene, 2);
    assert_eq!(
        cached
            .update_per_light_shadow_maps_cached(&scene, &specs)
            .unwrap(),
        stats(2, 0, 0)
    );
    compare(&scene, &specs);
    cached.clear_static_batch();
    forced.clear_static_batch();
    assert_eq!(
        cached
            .update_per_light_shadow_maps_cached(&scene, &specs)
            .unwrap(),
        stats(2, 0, 0)
    );
    compare(&scene, &specs);
    let mut invalid = specs.clone();
    invalid[1].light_index = invalid[0].light_index;
    assert!(cached
        .update_per_light_shadow_maps_cached(&scene, &invalid)
        .is_err());
    assert_eq!(
        cached
            .update_per_light_shadow_maps_cached(&scene, &specs)
            .unwrap(),
        stats(0, 2, 0)
    );
    compare(&scene, &specs);
    // A forced per-light call or legacy map update must not overwrite the
    // textures held by the cache. Restore the cache and compare to fresh maps.
    let alt = fixture::specs(&mut scene, -0.4);
    cached
        .render_per_light_shadow_maps_on_gpu(&scene, &alt)
        .unwrap();
    specs = fixture::specs(&mut scene, 0.7);
    specs.swap(0, 1);
    specs[0].width = 128;
    assert_eq!(
        cached
            .update_per_light_shadow_maps_cached(&scene, &specs)
            .unwrap(),
        stats(0, 2, 0)
    );
    compare(&scene, &specs);
    cached.render_shadow_map_on_gpu(
        &scene,
        alt[0].light_vp,
        96,
        96,
        alt[0].bias,
        alt[0].pcf,
        alt[0].darkness,
    );
    assert_eq!(
        cached
            .update_per_light_shadow_maps_cached(&scene, &specs)
            .unwrap(),
        stats(0, 2, 0)
    );
    compare(&scene, &specs);
    cached.clear_per_light_shadows();
    assert_eq!(
        cached
            .update_per_light_shadow_maps_cached(&scene, &specs)
            .unwrap(),
        stats(2, 0, 2)
    );
    compare(&scene, &specs);
    cached.clear_shadows();
    assert_eq!(
        cached
            .update_per_light_shadow_maps_cached(&scene, &specs)
            .unwrap(),
        stats(2, 0, 2)
    );
    compare(&scene, &specs);
}
