//! Regression for multiple moving objects and lights, with fixed camera.
#[path = "../examples/sombras_multiples_shared/mod.rs"]
mod fixture;
use nova3d::light_shadows::{CpuShadowCache, LightShadowSpec};
use nova3d::math::{radians, Vec3};
use nova3d::retro_style::RetroSettings;
use nova3d::texture::TextureQuality;
use nova3d::{Camera, Light, Scene, SoftwareBackend, Transform};
fn make_scene() -> (Scene, Camera) {
    let (mut scene, camera) = fixture::scene();
    let template = scene.objects[13].clone();
    for i in 0..4 {
        let mut o = template.clone();
        o.transform = Transform::at(Vec3::new(-2.5 + i as f32 * 1.5, 0.3, 2.2))
            .with_scale(Vec3::new(0.4, 0.6, 0.4))
            .to_matrix();
        scene.objects.push(o);
    }
    (scene, camera)
}
fn update(scene: &mut Scene, i: usize) -> Vec<(LightShadowSpec, Camera)> {
    for j in 0..4 {
        scene.objects[15 + j].transform.m[3] =
            -2.5 + j as f32 * 1.5 + 0.15 * (i as f32 * 0.4 + j as f32).sin();
    }
    if let Light::Point { position, .. } = &mut scene.lights[2] {
        position.x = 2.5 + 0.4 * (i as f32 * 0.3).sin();
    }
    fixture::specs(scene, i as f32 * 0.3)
        .into_iter()
        .map(|mut spec| {
            spec.width = 64;
            spec.height = 64;
            let p = match scene.lights[spec.light_index] {
                Light::Point { position, .. } => position,
                _ => unreachable!(),
            };
            let mut camera = Camera::new(p, Vec3::new(0., 0.5, 0.), radians(112.), 1.);
            camera.near = 0.4;
            camera.far = 32.;
            spec.light_vp = camera.view_projection();
            (spec, camera)
        })
        .collect()
}
#[test]
fn cpu_multi_object_multi_light_cache_matches_fresh() {
    let (mut scene, camera) = make_scene();
    let mut cached = CpuShadowCache::new();
    let cpu = SoftwareBackend::new(96, 72);
    let quality = TextureQuality {
        mipmaps: true,
        anisotropic_4x: false,
    };
    let mut hashes = Vec::new();
    for i in 0..8 {
        let views = update(&mut scene, i);
        let st = cached.update(&scene, &views).unwrap();
        assert_eq!(st.rendered, 2);
        let mut fresh = CpuShadowCache::new();
        fresh.update(&scene, &views).unwrap();
        assert_eq!(
            cached.maps().iter().map(|m| &m.depth).collect::<Vec<_>>(),
            fresh.maps().iter().map(|m| &m.depth).collect::<Vec<_>>()
        );
        let a = cpu
            .render_scene_with_light_shadows(
                &scene,
                &camera,
                RetroSettings::default(),
                fixture::fog(),
                quality,
                cached.maps(),
            )
            .unwrap();
        let b = cpu
            .render_scene_with_light_shadows(
                &scene,
                &camera,
                RetroSettings::default(),
                fixture::fog(),
                quality,
                fresh.maps(),
            )
            .unwrap();
        assert_eq!(a.hash(), b.hash());
        hashes.push(a.hash());
    }
    hashes.sort_unstable();
    hashes.dedup();
    assert!(hashes.len() > 4, "scene must actually change");
}
#[cfg(feature = "gpu")]
#[test]
#[ignore = "requires real or software wgpu adapter"]
fn gpu_multiple_moving_objects_and_lights_match_rebuilt_batch() {
    use nova3d::gpu_backend::GpuBackend;
    let (mut scene, camera) = make_scene();
    let full = GpuBackend::new(96, 72).unwrap();
    let suffix = GpuBackend::new(96, 72).unwrap();
    let quality = TextureQuality {
        mipmaps: true,
        anisotropic_4x: false,
    };
    full.set_texture_quality(quality);
    suffix.set_texture_quality(quality);
    full.set_validated_static_scene(&scene, scene.objects.len());
    suffix.set_validated_static_scene(&scene, 15);
    for i in 0..8 {
        let views = update(&mut scene, i);
        let specs: Vec<_> = views.iter().map(|x| x.0).collect();
        assert_eq!(
            full.update_per_light_shadow_maps_cached(&scene, &specs)
                .unwrap()
                .rendered,
            2
        );
        assert_eq!(
            suffix
                .update_per_light_shadow_maps_cached(&scene, &specs)
                .unwrap()
                .rendered,
            2
        );
        let a = full.render_with_effects(&scene, &camera, RetroSettings::default(), fixture::fog());
        let b =
            suffix.render_with_effects(&scene, &camera, RetroSettings::default(), fixture::fog());
        assert_eq!(a.hash(), b.hash(), "frame {i}");
    }
    assert!(full.static_batch_build_count() > 1);
    assert_eq!(suffix.static_batch_build_count(), 1);
}
