//! Clearly separated moving 3D surfaces should preserve near visibility.
#[path = "../examples/geometria_cercana_shared/mod.rs"]
mod fixture;
use nova3d::{fog::FogSettings, retro_style::RetroSettings, SoftwareBackend};
#[test]
fn cpu_separacion_clara_en_ambos_ordenes() {
    let cpu = SoftwareBackend::new(fixture::W, fixture::H);
    for ortho in [false, true] {
        for slope in 0..3 {
            for sep in [-0.01, 0.01] {
                for frame in 0..8 {
                    let (mut s, camera) = fixture::scene(slope, frame, sep, ortho);
                    let a = s.objects[0].clone();
                    let b = s.objects[1].clone();
                    let r = |s: &nova3d::Scene| {
                        cpu.render_scene_with_effects(
                            s,
                            &camera,
                            RetroSettings::default(),
                            FogSettings::default(),
                        )
                    };
                    s.objects = vec![a.clone()];
                    let fa = r(&s);
                    s.objects = vec![b.clone()];
                    let fb = r(&s);
                    s.objects = vec![a.clone(), b.clone()];
                    let ab = r(&s);
                    s.objects = vec![b, a];
                    let ba = r(&s);
                    let mut shared = 0;
                    for (((a, b), c), d) in fa
                        .pixels
                        .iter()
                        .zip(&fb.pixels)
                        .zip(&ab.pixels)
                        .zip(&ba.pixels)
                    {
                        if a.depth < 1. && b.depth < 1. {
                            shared += 1;
                            let expected = if sep > 0. { 2 } else { 0 };
                            assert!(
                                c.color[expected] > 200 && d.color[expected] > 200,
                                "ortho={ortho} slope={slope} sep={sep} frame={frame}"
                            );
                        }
                    }
                    assert!(shared > 300);
                }
            }
        }
    }
}
#[cfg(feature = "gpu")]
#[test]
#[ignore = "requires offscreen GPU adapter"]
fn gpu_separacion_clara_en_ambos_ordenes() {
    use nova3d::gpu_backend::GpuBackend;
    let gpu = GpuBackend::new(fixture::W, fixture::H).expect("adapter");
    eprintln!("adapter={}", gpu.adapter_info);
    for ortho in [false, true] {
        for slope in 0..3 {
            for sep in [-0.01, 0.01] {
                for frame in 0..8 {
                    let (mut s, camera) = fixture::scene(slope, frame, sep, ortho);
                    let a = s.objects[0].clone();
                    let b = s.objects[1].clone();
                    let r = |s: &nova3d::Scene| {
                        gpu.render_effects_with_depth(
                            s,
                            &camera,
                            RetroSettings::default(),
                            FogSettings::default(),
                        )
                        .unwrap()
                    };
                    s.objects = vec![a.clone()];
                    let fa = r(&s);
                    s.objects = vec![b.clone()];
                    let fb = r(&s);
                    s.objects = vec![a.clone(), b.clone()];
                    let ab = r(&s);
                    s.objects = vec![b, a];
                    let ba = r(&s);
                    let mut shared = 0;
                    for (((a, b), c), d) in fa
                        .pixels
                        .iter()
                        .zip(&fb.pixels)
                        .zip(&ab.pixels)
                        .zip(&ba.pixels)
                    {
                        if a.depth < 1. && b.depth < 1. {
                            shared += 1;
                            let expected = if sep > 0. { 2 } else { 0 };
                            assert!(
                                c.color[expected] > 200 && d.color[expected] > 200,
                                "ortho={ortho} slope={slope} sep={sep} frame={frame}"
                            );
                        }
                    }
                    assert!(shared > 300);
                }
            }
        }
    }
}
