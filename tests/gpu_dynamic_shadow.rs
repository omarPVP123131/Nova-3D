#![cfg(feature = "gpu")]
#[path = "../examples/shadow_shared/mod.rs"]
mod fixture;
use nova3d::fog::FogSettings;
use nova3d::gpu_backend::GpuBackend;
use nova3d::retro_style::RetroSettings;
use nova3d::{Backend, Color, SoftwareBackend};
fn colors(f: &nova3d::Framebuffer) -> Vec<[u8; 4]> {
    f.pixels.iter().map(|p| p.color).collect()
}
fn mean(a: &nova3d::Framebuffer, b: &nova3d::Framebuffer) -> f64 {
    let sum: u64 = a
        .pixels
        .iter()
        .zip(&b.pixels)
        .map(|(x, y)| {
            (0..3)
                .map(|c| x.color[c].abs_diff(y.color[c]) as u64)
                .sum::<u64>()
        })
        .sum();
    sum as f64 / (a.width * a.height * 3) as f64
}
#[test]
#[ignore = "requires a wgpu adapter"]
fn moving_light_independently_generated_maps_and_disable() {
    let (w, h) = (128, 96);
    let (mut scene, cam) = fixture::scene();
    let mut cpu = SoftwareBackend::new(w, h);
    let gpu = GpuBackend::new(w, h).unwrap();
    eprintln!("adapter {}", gpu.adapter_info);
    let mut masks = Vec::new();
    for (n, t) in [-1.1, 0.0, 1.1].into_iter().enumerate() {
        let lc = fixture::light_camera(&mut scene, t);
        let map = fixture::cpu_shadow(&scene, &lc, 128);
        assert!(
            map.iter().filter(|d| **d < 0.999).count() > 200,
            "CPU map is empty"
        );
        fixture::configure_cpu(&mut cpu, map.clone(), &lc, 128);
        for pcf in [1, 3, 5] {
            cpu.shadow_pcf = pcf;
            gpu.render_shadow_map_on_gpu(
                &scene,
                lc.view_projection(),
                128,
                128,
                fixture::BIAS,
                pcf,
                fixture::DARKNESS,
            );
            assert!(gpu.shadow_map_is_gpu_owned());
            let gpu_map = gpu.read_current_shadow_map().expect("GPU map readback");
            assert_eq!(gpu_map.len(), map.len());
            assert!(
                gpu_map.iter().filter(|d| **d < 0.999).count() > 200,
                "GPU map is empty"
            );
            let a = cpu.render_scene(&scene, &cam);
            let b = gpu.render_scene(&scene, &cam);
            let error = mean(&a, &b);
            eprintln!("position {n} pcf {pcf} separate maps mean={error:.4}/255");
            assert!(error < 3.0);
            gpu.set_shadow_map(
                &map,
                128,
                128,
                lc.view_projection(),
                fixture::BIAS,
                pcf,
                fixture::DARKNESS,
            );
            assert!(!gpu.shadow_map_is_gpu_owned());
            let uploaded = gpu.render_scene(&scene, &cam);
            assert!(mean(&a, &uploaded) < 3.0);
            gpu.clear_shadows();
            cpu.shadow_map = None;
            let clean_cpu = cpu.render_scene(&scene, &cam);
            let clean_gpu = gpu.render_scene(&scene, &cam);
            let mask: Vec<_> = a
                .pixels
                .iter()
                .zip(&clean_cpu.pixels)
                .map(|(s, c)| s.color[0].abs_diff(c.color[0]) > 5)
                .collect();
            let changed = mask.iter().filter(|v| **v).count();
            eprintln!("position {n} pcf {pcf} changed={changed}");
            assert!(changed > 30, "no actual shadow");
            assert!(mean(&clean_cpu, &clean_gpu) < 3.);
            assert_ne!(colors(&b), colors(&clean_gpu));
            if pcf == 3 {
                masks.push(mask);
            }
            fixture::configure_cpu(&mut cpu, map.clone(), &lc, 128);
        }
    }
    assert!(
        masks[0]
            .iter()
            .zip(&masks[2])
            .filter(|(a, b)| a != b)
            .count()
            > 100,
        "shadow must move when light moves"
    );
}
#[test]
#[ignore = "requires a wgpu adapter"]
fn shadows_compose_with_fog_retro_and_different_render_sizes() {
    for (w, h) in [(96, 72), (73, 55)] {
        let (mut scene, mut camera) = fixture::scene();
        camera.aspect = w as f32 / h as f32;
        let lc = fixture::light_camera(&mut scene, 0.7);
        let mut cpu = SoftwareBackend::new(w, h);
        let gpu = GpuBackend::new(w, h).unwrap();
        let map = fixture::cpu_shadow(&scene, &lc, 128);
        fixture::configure_cpu(&mut cpu, map, &lc, 128);
        gpu.render_shadow_map_on_gpu(
            &scene,
            lc.view_projection(),
            128,
            128,
            fixture::BIAS,
            fixture::PCF,
            fixture::DARKNESS,
        );
        let fog = FogSettings {
            enabled: true,
            color: Color::rgb(0.2, 0.25, 0.27),
            start: 5.,
            end: 20.,
            opacity: 0.7,
        };
        let retro = RetroSettings::classic();
        let a = cpu.render_scene_with_effects(&scene, &camera, retro, fog);
        let b = gpu.render_with_effects(&scene, &camera, retro, fog);
        let error = mean(&a, &b);
        eprintln!("size {w}x{h} fog+retro mean={error:.4}/255");
        assert!(error < 3.);
    }
}
#[test]
#[ignore = "requires a wgpu adapter"]
fn bright_lighting_is_clamped_before_shadow_in_both_paths() {
    let (w, h) = (96, 72);
    let (mut scene, cam) = fixture::scene();
    if let nova3d::Light::Point { intensity, .. } = &mut scene.lights[1] {
        *intensity = 5.0;
    }
    let lc = fixture::light_camera(&mut scene, 0.);
    let mut cpu = SoftwareBackend::new(w, h);
    let map = fixture::cpu_shadow(&scene, &lc, 128);
    fixture::configure_cpu(&mut cpu, map.clone(), &lc, 128);
    let gpu = GpuBackend::new(w, h).unwrap();
    gpu.set_shadow_map(
        &map,
        128,
        128,
        lc.view_projection(),
        fixture::BIAS,
        fixture::PCF,
        fixture::DARKNESS,
    );
    let a = cpu.render_scene(&scene, &cam);
    let b = gpu.render_scene(&scene, &cam);
    let error = mean(&a, &b);
    eprintln!("bright with shadows mean={error:.4}/255");
    assert!(error < 0.05, "bright shadow mismatch: {error}");
}
