#[path = "../examples/sombras_multiples_shared/mod.rs"]
mod fixture;
use nova3d::light_shadows::{lightweight_shadow_specs, validate_specs, CpuShadowCache};
use nova3d::math::{radians, Vec3};
use nova3d::{Camera, Light};

#[test]
fn lightweight_is_explicit_and_preserves_first_light_and_projection() {
    let (mut s, _) = fixture::scene();
    let original = fixture::specs(&mut s, 0.);
    let result = lightweight_shadow_specs(&original);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].light_index, original[0].light_index);
    assert_eq!(result[0].light_vp.m, original[0].light_vp.m);
    assert_eq!(
        (result[0].width, result[0].height, result[0].pcf),
        (128, 128, 1)
    );
    assert_eq!(
        (original[0].width, original[0].height, original[0].pcf),
        (192, 192, 3)
    );
    assert!(lightweight_shadow_specs(&[]).is_empty());
    validate_specs(&s, &result).unwrap();
    let p = match s.lights[result[0].light_index] {
        Light::Point { position, .. } => position,
        _ => panic!(),
    };
    let mut camera = Camera::new(p, Vec3::new(0., 0.5, 0.), radians(112.), 1.);
    camera.near = 0.4;
    camera.far = 32.;
    let mut cache = CpuShadowCache::new();
    assert_eq!(
        cache
            .update(&s, &[(result[0], camera.clone())])
            .unwrap()
            .rendered,
        1
    );
    assert_eq!(cache.update(&s, &[(result[0], camera)]).unwrap().reused, 1);
    assert_eq!(cache.maps()[0].pcf, 1);
}

#[cfg(feature = "gpu")]
#[test]
#[ignore = "requires wgpu adapter"]
fn gpu_lightweight_cache_matches_regeneration_and_retains_light() {
    use nova3d::{fog::FogSettings, gpu_backend::GpuBackend, retro_style::RetroSettings};
    let (mut scene, camera) = fixture::scene();
    let original = fixture::specs(&mut scene, 0.);
    let light = lightweight_shadow_specs(&original);
    let g = GpuBackend::new(96, 72).unwrap();
    eprintln!("adapter {}", g.adapter_info);
    let first = g
        .update_per_light_shadow_maps_cached(&scene, &light)
        .unwrap();
    assert_eq!((first.rendered, first.reused), (1, 0));
    let second = g
        .update_per_light_shadow_maps_cached(&scene, &light)
        .unwrap();
    assert_eq!((second.rendered, second.reused), (0, 1));
    let cached = g.render_with_effects(
        &scene,
        &camera,
        RetroSettings::default(),
        FogSettings::default(),
    );
    g.render_per_light_shadow_maps_on_gpu(&scene, &light)
        .unwrap();
    let forced = g.render_with_effects(
        &scene,
        &camera,
        RetroSettings::default(),
        FogSettings::default(),
    );
    assert_eq!(
        cached.pixels.iter().map(|p| p.color).collect::<Vec<_>>(),
        forced.pixels.iter().map(|p| p.color).collect::<Vec<_>>()
    );
    assert_eq!(scene.lights.len(), 3);
    // Re-enable both maps: the omitted light's map must be restored.
    let restored = g
        .update_per_light_shadow_maps_cached(&scene, &original)
        .unwrap();
    assert!(restored.rendered >= 1);
}
