//! Regression: the opaque scene's depth can be reconstructed from isolated
//! objects, without assuming bit-exact cross-adapter rasterization.
#[path = "../examples/shadow_shared/mod.rs"]
mod fixture;
use nova3d::{
    fog::FogSettings, math::Vec3, retro_style::RetroSettings, Scene, SoftwareBackend, Transform,
};
fn scene_at(frame: usize) -> (Scene, nova3d::Camera) {
    let (mut s, c) = fixture::scene();
    s.objects[1].transform = Transform::at(Vec3::new(-1.5 + 3. * frame as f32 / 23., 1.25, 0.))
        .with_scale(Vec3::new(1.8, 2.5, 1.8))
        .to_matrix();
    (s, c)
}
fn subset(s: &Scene, index: usize) -> Scene {
    Scene {
        objects: vec![s.objects[index].clone()],
        lights: s.lights.clone(),
        background: s.background,
    }
}
#[test]
fn cpu_scene_depth_matches_min_of_independent_object_depths() {
    let cpu = SoftwareBackend::new(320, 240);
    let settings = RetroSettings::default();
    let fog = FogSettings::default();
    for frame in [0, 8, 10, 12, 23] {
        let (s, c) = scene_at(frame);
        let all = cpu.render_scene_with_effects(&s, &c, settings, fog);
        let layers = (0..s.objects.len())
            .map(|i| cpu.render_scene_with_effects(&subset(&s, i), &c, settings, fog))
            .collect::<Vec<_>>();
        let mut hits = 0;
        for (i, p) in all.pixels.iter().enumerate() {
            let d = layers.iter().fold(1f32, |v, l| v.min(l.pixels[i].depth));
            assert!((d - p.depth).abs() < 0.000001);
            hits += usize::from(p.depth < 1.);
        }
        assert!(hits > 40000);
    }
}
#[cfg(feature = "gpu")]
#[test]
#[ignore = "requires wgpu adapter; this scene's thresholds do not guarantee general parity"]
fn gpu_and_cpu_object_mask_comparison_is_bounded() {
    use nova3d::gpu_backend::GpuBackend;
    let cpu = SoftwareBackend::new(320, 240);
    let gpu = GpuBackend::new(320, 240).unwrap();
    let settings = RetroSettings::default();
    let fog = FogSettings::default();
    let mut events = 0;
    for frame in 0..24 {
        let (s, c) = scene_at(frame);
        let a = cpu.render_scene_with_effects(&s, &c, settings, fog);
        let b = gpu
            .render_effects_with_depth(&s, &c, settings, fog)
            .unwrap();
        let mut al = Vec::new();
        let mut bl = Vec::new();
        for i in 0..s.objects.len() {
            let p = subset(&s, i);
            al.push(cpu.render_scene_with_effects(&p, &c, settings, fog));
            bl.push(
                gpu.render_effects_with_depth(&p, &c, settings, fog)
                    .unwrap(),
            );
        }
        let mut common = 0;
        let mut outliers = 0;
        let mut explained = 0;
        for (i, (p, q)) in a.pixels.iter().zip(&b.pixels).enumerate() {
            let min_a = al.iter().fold(1f32, |v, l| v.min(l.pixels[i].depth));
            let min_b = bl.iter().fold(1f32, |v, l| v.min(l.pixels[i].depth));
            assert!((min_a - p.depth).abs() < 0.000001);
            assert!((min_b - q.depth).abs() < 0.000001);
            if p.depth < 1. && q.depth < 1. {
                common += 1;
                if (p.depth - q.depth).abs() > 0.00001 {
                    outliers += 1;
                    explained += usize::from(
                        al.iter()
                            .zip(&bl)
                            .any(|(x, y)| (x.pixels[i].depth < 1.) != (y.pixels[i].depth < 1.)),
                    );
                }
            }
        }
        eprintln!(
            "frame={frame} common={common} outliers={outliers} object_mask_differences={explained}"
        );
        assert!(common > 40000 && outliers <= 12);
        events += outliers;
    }
    eprintln!("adapter={} depth outliers={events}", gpu.adapter_info);
}
