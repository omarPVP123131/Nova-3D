#![cfg(feature = "gpu")]
#[path = "../examples/materiales_shared/mod.rs"]
mod fixture;
use nova3d::fog::FogSettings;
use nova3d::gpu_backend::GpuBackend;
use nova3d::retro_style::RetroSettings;
use nova3d::texture::FilterMode;
use nova3d::{Backend, SoftwareBackend};
fn err(a: &nova3d::Framebuffer, b: &nova3d::Framebuffer) -> f64 {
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
fn changes(a: &nova3d::Framebuffer, b: &nova3d::Framebuffer) -> usize {
    a.pixels
        .iter()
        .zip(&b.pixels)
        .filter(|(x, y)| (0..3).any(|c| x.color[c].abs_diff(y.color[c]) >= 8))
        .count()
}
#[test]
#[ignore = "requires wgpu adapter"]
fn textured_materials_lighting_fog_shadows_retro_match() {
    let (w, h) = (128, 96);
    let gpu = GpuBackend::new(w, h).unwrap();
    let mut cpu = SoftwareBackend::new(w, h);
    eprintln!("adapter {}", gpu.adapter_info);
    for filter in [FilterMode::Nearest, FilterMode::Bilinear] {
        let (mut s, c) = fixture::scene(filter);
        let lc = fixture::light_camera(&mut s, 0.7);
        let map = fixture::cpu_map(&s, &lc);
        fixture::configure_cpu(&mut cpu, map, &lc);
        gpu.render_shadow_map_on_gpu(
            &s,
            lc.view_projection(),
            fixture::MAP,
            fixture::MAP,
            fixture::BIAS,
            fixture::PCF,
            fixture::DARKNESS,
        );
        for retro in [RetroSettings::default(), RetroSettings::classic()] {
            let a = cpu.render_scene_with_effects(&s, &c, retro, fixture::fog());
            let b = gpu.render_with_effects(&s, &c, retro, fixture::fog());
            let e = err(&a, &b);
            eprintln!(
                "filter={filter:?} bits={} mean={e:.4}/255",
                retro.color_bits
            );
            assert!(e < 3.0);
            let no_fog = cpu.render_scene_with_effects(&s, &c, retro, FogSettings::default());
            assert!(changes(&a, &no_fog) > 200, "fog must contribute");
            cpu.shadow_map = None;
            let no_shadows = cpu.render_scene_with_effects(&s, &c, retro, fixture::fog());
            assert!(changes(&a, &no_shadows) > 30, "shadow must contribute");
            fixture::configure_cpu(&mut cpu, fixture::cpu_map(&s, &lc), &lc);
            let (mut plain, _) = fixture::scene(filter);
            fixture::light_camera(&mut plain, 0.7);
            for obj in &mut plain.objects {
                obj.material.diffuse_texture = None;
            }
            let untextured = cpu.render_scene_with_effects(&plain, &c, retro, fixture::fog());
            assert!(changes(&a, &untextured) > 1000, "textures must contribute");
        }
        let a = cpu.render_scene(&s, &c);
        let b = gpu.render_scene(&s, &c);
        assert!(err(&a, &b) < 3.);
        gpu.clear_shadows();
        cpu.shadow_map = None;
    }
}
#[test]
#[ignore = "requires wgpu adapter"]
fn nearest_and_bilinear_are_distinct_and_match_cpu() {
    let (w, h) = (128, 96);
    let gpu = GpuBackend::new(w, h).unwrap();
    let cpu = SoftwareBackend::new(w, h);
    let (nearest, cam) = fixture::scene(FilterMode::Nearest);
    let (smooth, _) = fixture::scene(FilterMode::Bilinear);
    let a = cpu.render_scene(&nearest, &cam);
    let b = cpu.render_scene(&smooth, &cam);
    let x = gpu.render_scene(&nearest, &cam);
    let y = gpu.render_scene(&smooth, &cam);
    assert!(changes(&a, &b) > 50, "filters should visibly differ");
    assert!(changes(&x, &y) > 50, "GPU filter selection must work");
    assert!(err(&a, &x) < 3.);
    assert!(err(&b, &y) < 3.);
}
