//! Opt-in material offset: test order, foreground, cache, and default behavior.
#[path = "../examples/sesgo_shared/mod.rs"]
mod fixture;
use nova3d::{Backend, Color, SoftwareBackend};

#[test]
fn values_are_clamped_and_nonfinite_are_disabled() {
    let mut m = nova3d::Material::default();
    assert_eq!(m.normalized_depth_bias(), 0.);
    for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        m.depth_bias = value;
        assert_eq!(m.normalized_depth_bias(), 0.);
    }
    m.depth_bias = 10.;
    assert_eq!(m.normalized_depth_bias(), 0.001);
    m.depth_bias = -10.;
    assert_eq!(m.normalized_depth_bias(), -0.001);
}
#[test]
fn cpu_overlay_and_nearer_geometry_keep_order_while_bias_is_explicit() {
    let cpu = SoftwareBackend::new(320, 240);
    for i in 0..24 {
        let (mut s, camera) = fixture::scene(i, -0.00003, true);
        let first = cpu.render_scene(&s, &camera);
        s.objects.reverse();
        let reverse = cpu.render_scene(&s, &camera);
        assert_eq!(first.hash(), reverse.hash(), "frame {i}");
        let mut single = nova3d::Scene::new();
        single.background = s.background;
        single.add_light(nova3d::Light::ambient(Color::WHITE, 1.));
        single.objects = vec![s.objects[0].clone()];
        let front = cpu.render_scene(&single, &camera);
        let green = front
            .pixels
            .iter()
            .zip(&first.pixels)
            .filter(|(a, b)| a.color[1] > 200 && b.color[1] > 200 && b.color[0] < 20)
            .count();
        assert!(green > 200, "foreground was occluded: {green}");
        assert!(
            first.pixels.iter().filter(|p| p.color[2] > 200).count() > 4000,
            "overlay should be visible"
        );
    }
}
#[test]
fn explicit_offset_can_override_physically_closer_surface_and_depth_mode_ignores_it() {
    use nova3d::RenderMode;
    let cpu = SoftwareBackend::new(320, 240);
    let (mut scene, camera) = fixture::scene(12, 0.0, true);
    // Foreground is only 0.00001 world units closer than the overlay.
    scene.objects[2].transform.m[11] = -0.07999;
    let unbiased = cpu.render_scene(&scene, &camera);
    scene.objects[1].material.depth_bias = -0.00003;
    let biased = cpu.render_scene(&scene, &camera);
    let hidden = unbiased
        .pixels
        .iter()
        .zip(&biased.pixels)
        .filter(|(a, b)| a.color[1] > 200 && a.color[0] < 20 && a.color[2] < 20 && b.color[2] > 200)
        .count();
    assert!(
        hidden > 100,
        "test must demonstrate real depth can be overridden: {hidden}"
    );
    let mut depth = SoftwareBackend::new(320, 240);
    depth.mode = RenderMode::Depth;
    let biased_depth = depth.render_scene(&scene, &camera);
    scene.objects[1].material.depth_bias = 0.0;
    let unbiased_depth = depth.render_scene(&scene, &camera);
    assert_eq!(
        biased_depth
            .pixels
            .iter()
            .map(|p| p.depth.to_bits())
            .collect::<Vec<_>>(),
        unbiased_depth
            .pixels
            .iter()
            .map(|p| p.depth.to_bits())
            .collect::<Vec<_>>()
    );
}

#[cfg(feature = "gpu")]
#[test]
#[ignore = "requires a wgpu adapter"]
fn gpu_overlay_matches_order_and_validated_static_batch_updates() {
    use nova3d::gpu_backend::GpuBackend;
    let cpu = SoftwareBackend::new(320, 240);
    let gpu = GpuBackend::new(320, 240).expect("adapter required");
    eprintln!("{}", gpu.adapter_info);
    for i in 0..24 {
        let (mut s, camera) = fixture::scene(i, -0.00003, true);
        let a = cpu.render_scene(&s, &camera);
        let b = gpu.render_scene(&s, &camera);
        s.objects.reverse();
        let ar = cpu.render_scene(&s, &camera);
        let br = gpu.render_scene(&s, &camera);
        assert_eq!(a.hash(), ar.hash(), "CPU frame {i}");
        assert_eq!(b.hash(), br.hash(), "GPU frame {i}");
        let mut high = 0usize;
        let mut sum = 0u64;
        for (p, q) in a.pixels.iter().zip(&b.pixels) {
            let ds = [
                p.color[0].abs_diff(q.color[0]),
                p.color[1].abs_diff(q.color[1]),
                p.color[2].abs_diff(q.color[2]),
            ];
            high += usize::from(*ds.iter().max().unwrap() > 24);
            sum += ds.iter().map(|&v| u64::from(v)).sum::<u64>();
        }
        assert!(
            high < 250 && (sum as f64) / (320. * 240. * 3.) < 0.5,
            "frame {i}, high={high}, mean={}",
            (sum as f64) / (320. * 240. * 3.)
        );
    }
    let (mut scene, camera) = fixture::scene(0, 0., false);
    gpu.set_validated_static_scene(&scene, scene.objects.len());
    let n = gpu.static_batch_build_count();
    let _ = gpu.render_scene(&scene, &camera);
    scene.objects[1].material.depth_bias = -0.00003;
    let changed = gpu.render_scene(&scene, &camera);
    assert_eq!(
        gpu.static_batch_build_count(),
        n + 1,
        "validated batch must rebuild on material bias"
    );
    gpu.clear_static_batch();
    let direct = gpu.render_scene(&scene, &camera);
    assert_eq!(changed.hash(), direct.hash());

    // Shadow-map geometry is unaffected by the camera-only material offset.
    gpu.render_shadow_map_on_gpu(&scene, camera.view_projection(), 96, 72, 0.003, 3, 0.5);
    let biased_map = gpu.read_current_shadow_map().unwrap();
    scene.objects[1].material.depth_bias = 0.0;
    gpu.render_shadow_map_on_gpu(&scene, camera.view_projection(), 96, 72, 0.003, 3, 0.5);
    let unbiased_map = gpu.read_current_shadow_map().unwrap();
    assert_eq!(biased_map, unbiased_map);
}

#[cfg(feature = "gpu")]
#[test]
#[ignore = "requires a wgpu adapter"]
fn gpu_cpu_offset_with_fog_and_near_plane_clipping() {
    use nova3d::{fog::FogSettings, gpu_backend::GpuBackend, retro_style::RetroSettings};
    let cpu = SoftwareBackend::new(320, 240);
    let gpu = GpuBackend::new(320, 240).unwrap();
    let fog = FogSettings {
        enabled: true,
        color: Color::rgb(0.2, 0.2, 0.2),
        start: 4.,
        end: 8.,
        opacity: 0.7,
    };
    for bias in [-0.001, 0.001] {
        let (mut scene, mut camera) = fixture::scene(12, bias, false);
        // Remove the coplanar base so the test isolates clipping and fog.
        scene.objects.remove(0);
        camera.near = 6.0;
        camera.far = 30.0;
        let a = cpu.render_scene_with_effects(&scene, &camera, RetroSettings::default(), fog);
        let b = gpu.render_with_effects(&scene, &camera, RetroSettings::default(), fog);
        let sum: u64 = a
            .pixels
            .iter()
            .zip(&b.pixels)
            .map(|(x, y)| {
                (0..3)
                    .map(|c| u64::from(x.color[c].abs_diff(y.color[c])))
                    .sum::<u64>()
            })
            .sum();
        let mean = sum as f64 / (320. * 240. * 3.);
        let foreground = a
            .pixels
            .iter()
            .filter(|p| p.color[2] > p.color[0] + 20)
            .count();
        eprintln!(
            "near clipping with fog bias={bias} mean RGB error={mean:.5} foreground={foreground}"
        );
        assert!(foreground > 500 && mean < 0.5);
    }
}
