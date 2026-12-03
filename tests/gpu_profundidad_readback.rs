//! Explicit real main-depth readback (not the legacy Framebuffer placeholder).
#![cfg(feature = "gpu")]
#[path = "../examples/sesgo_recorte_shared/mod.rs"]
mod fixture;
use nova3d::{gpu_backend::GpuBackend, retro_style::RetroSettings, Scene, SoftwareBackend};

#[test]
#[ignore = "requires a wgpu adapter with Depth32Float copy support"]
fn depth_readback_matches_cpu_and_clear_with_padded_rows() {
    for (w, h) in [(257, 193), (64, 48)] {
        let gpu = GpuBackend::new(w, h).unwrap();
        let cpu = SoftwareBackend::new(w, h);
        eprintln!("adapter={} size={w}x{h}", gpu.adapter_info);
        for ortho in [false, true] {
            for far in [false, true] {
                for bias in fixture::BIASES {
                    for snap in [0.0, 3.0] {
                        let settings = RetroSettings {
                            vertex_snap: snap,
                            ..RetroSettings::default()
                        };
                        let (scene, camera) = fixture::scene(ortho, far, 12, bias);
                        let a = cpu.render_scene_with_effects(
                            &scene,
                            &camera,
                            settings,
                            fixture::fog(false),
                        );
                        let b = gpu
                            .render_depth_readback(&scene, &camera, settings)
                            .unwrap();
                        assert_eq!(b.len(), (w * h) as usize);
                        let (mut both, mut mismatch, mut max_error) = (0, 0, 0f32);
                        for (p, &d) in a.pixels.iter().zip(&b) {
                            assert!(d.is_finite() && (0.0..=1.0).contains(&d));
                            let (x, y) = (p.depth < 1., d < 1.);
                            mismatch += usize::from(x != y);
                            if x && y {
                                both += 1;
                                max_error = max_error.max((p.depth - d).abs());
                            }
                        }
                        eprintln!("ortho={ortho} far={far} bias={bias} snap={snap} common={both} mismatch={mismatch} max={max_error}");
                        assert!(both > 20 && mismatch <= 60 && max_error < 0.00003);
                    }
                }
            }
        }
        let (_, camera) = fixture::scene(false, false, 12, 0.0);
        let blank = gpu
            .render_depth_readback(&Scene::new(), &camera, RetroSettings::default())
            .unwrap();
        assert!(
            blank.iter().all(|&d| d == 1.0),
            "depth must clear after a filled frame"
        );
    }
}

#[test]
#[ignore = "requires a wgpu adapter with Depth32Float copy support"]
fn depth_readback_reflects_bias_and_occlusion_without_changing_color_api() {
    use nova3d::Backend;
    let gpu = GpuBackend::new(257, 193).unwrap();
    let settings = RetroSettings::default();
    let (near, camera) = fixture::scene(false, true, 12, -0.001);
    let (far, _) = fixture::scene(false, true, 12, 0.001);
    let before = gpu.render_scene(&near, &camera);
    let a = gpu.render_depth_readback(&near, &camera, settings).unwrap();
    let b = gpu.render_depth_readback(&far, &camera, settings).unwrap();
    let (mut scene, _) = fixture::scene(false, true, 12, -0.001);
    scene.objects.extend(far.objects.clone());
    let ab = gpu
        .render_depth_readback(&scene, &camera, settings)
        .unwrap();
    scene.objects.reverse();
    let ba = gpu
        .render_depth_readback(&scene, &camera, settings)
        .unwrap();
    let mut common = 0;
    for (((&x, &y), &u), &v) in a.iter().zip(&b).zip(&ab).zip(&ba) {
        assert!((u - x.min(y)).abs() < 0.000002 && (v - x.min(y)).abs() < 0.000002);
        if x < 1. && y < 1. {
            common += 1;
            assert!(((y - x) - 0.002).abs() < 0.000002);
        }
    }
    assert!(common > 500);
    let after = gpu.render_scene(&near, &camera);
    assert_eq!(before.hash(), after.hash());
    assert!(
        before.pixels.iter().all(|p| p.depth == 0.5),
        "legacy framebuffer contract unchanged"
    );
    eprintln!("adapter={} common bias samples={common}", gpu.adapter_info);
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn depth_obeys_culling_snap_and_ignores_color_post_settings() {
    use nova3d::gpu_backend::GpuCullMode;
    let gpu = GpuBackend::new(257, 193).unwrap();
    let (scene, camera) = fixture::scene(false, true, 12, 0.0);
    let plain = RetroSettings::default();
    let a = gpu.render_depth_readback(&scene, &camera, plain).unwrap();
    let colors = RetroSettings {
        color_bits: 3,
        dither: true,
        ..plain
    };
    assert_eq!(
        a,
        gpu.render_depth_readback(&scene, &camera, colors).unwrap()
    );
    let snapped = RetroSettings {
        vertex_snap: 3.0,
        ..plain
    };
    let s = gpu.render_depth_readback(&scene, &camera, snapped).unwrap();
    let difference = a
        .iter()
        .zip(&s)
        .filter(|(x, y)| (*x < &1.0) != (*y < &1.0))
        .count();
    assert!(difference > 10, "snapping must change real coverage");
    gpu.set_backface_culling(GpuCullMode::BackCcw);
    let ccw = gpu.render_depth_readback(&scene, &camera, plain).unwrap();
    gpu.set_backface_culling(GpuCullMode::BackCw);
    let cw = gpu.render_depth_readback(&scene, &camera, plain).unwrap();
    let count = |v: &[f32]| v.iter().filter(|&&x| x < 1.0).count();
    let (base, one, two) = (count(&a), count(&ccw), count(&cw));
    eprintln!(
        "adapter={} snap coverage changes={difference}, culling off={base} ccw={one} cw={two}",
        gpu.adapter_info
    );
    assert!(base > 1000 && ((one == 0 && two == base) || (two == 0 && one == base)));
}
