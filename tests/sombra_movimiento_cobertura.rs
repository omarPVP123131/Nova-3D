//! Non-vacuous shadow movement tests; no bitwise GPU parity claim.
#[path = "../examples/shadow_shared/mod.rs"]
mod fixture;
use nova3d::{
    fog::FogSettings, math::Vec3, retro_style::RetroSettings, SoftwareBackend, Transform,
};
fn scene(motion: &str, t: f32) -> (nova3d::Scene, nova3d::Camera, nova3d::Camera) {
    let (mut s, c) = fixture::scene();
    if motion == "caster" {
        s.objects[1].transform = Transform::at(Vec3::new(t * 1.1, 1.25, 0.))
            .with_scale(Vec3::new(1.8, 2.5, 1.8))
            .to_matrix();
    }
    let light = fixture::light_camera(&mut s, if motion == "light" { t } else { 0. });
    (s, c, light)
}
fn mask(a: &nova3d::Framebuffer, b: &nova3d::Framebuffer) -> Vec<bool> {
    a.pixels
        .iter()
        .zip(&b.pixels)
        .map(|(x, y)| (0..3).any(|k| x.color[k].abs_diff(y.color[k]) > 5))
        .collect()
}
fn check(masks: &[Vec<bool>], kind: &str) {
    for m in masks {
        let count = m.iter().filter(|&&v| v).count();
        assert!(count > 30, "{kind}: empty shadow {count}");
    }
    let change = masks[0]
        .iter()
        .zip(&masks[2])
        .filter(|(a, b)| a != b)
        .count();
    assert!(change > 20, "{kind}: no shadow movement {change}");
}
#[test]
fn cpu_shadow_changes_when_light_or_caster_moves() {
    let mut cpu = SoftwareBackend::new(192, 144);
    for m in ["light", "caster"] {
        let mut masks = Vec::new();
        for t in [-1.1, 0., 1.1] {
            let (s, c, lc) = scene(m, t);
            let d = fixture::cpu_shadow(&s, &lc, 128);
            assert!(d.iter().filter(|&&v| v < 1.).count() > 200);
            fixture::configure_cpu(&mut cpu, d, &lc, 128);
            let on = cpu.render_scene_with_effects(
                &s,
                &c,
                RetroSettings::default(),
                FogSettings::default(),
            );
            cpu.shadow_map = None;
            let off = cpu.render_scene_with_effects(
                &s,
                &c,
                RetroSettings::default(),
                FogSettings::default(),
            );
            masks.push(mask(&on, &off));
        }
        check(&masks, m);
    }
}
#[cfg(feature = "gpu")]
#[test]
#[ignore = "requires wgpu adapter; no physical GPU guarantee"]
fn gpu_shadow_changes_when_light_or_caster_moves() {
    let gpu = nova3d::gpu_backend::GpuBackend::new(192, 144).unwrap();
    eprintln!("adapter={}", gpu.adapter_info);
    for m in ["light", "caster"] {
        let mut masks = Vec::new();
        for t in [-1.1, 0., 1.1] {
            let (s, c, lc) = scene(m, t);
            gpu.render_shadow_map_on_gpu(
                &s,
                lc.view_projection(),
                128,
                128,
                fixture::BIAS,
                fixture::PCF,
                fixture::DARKNESS,
            );
            let depth = gpu.read_current_shadow_map().unwrap();
            assert!(depth.iter().filter(|&&v| v < 1.).count() > 200);
            let on = gpu
                .render_effects_with_depth(&s, &c, RetroSettings::default(), FogSettings::default())
                .unwrap();
            gpu.clear_shadows();
            let off = gpu
                .render_effects_with_depth(&s, &c, RetroSettings::default(), FogSettings::default())
                .unwrap();
            masks.push(mask(&on, &off));
        }
        check(&masks, m);
    }
}
