//! Camera clip + fog interaction with opt-in material depth offset.
#[path = "../examples/sesgo_recorte_shared/mod.rs"]
mod fixture;
use nova3d::{retro_style::RetroSettings, SoftwareBackend};
fn render(
    cpu: &SoftwareBackend,
    ortho: bool,
    far: bool,
    frame: usize,
    bias: f32,
    fog: bool,
) -> nova3d::Framebuffer {
    let (scene, cam) = fixture::scene(ortho, far, frame, bias);
    cpu.render_scene_with_effects(&scene, &cam, RetroSettings::default(), fixture::fog(fog))
}
fn visible(f: &nova3d::Framebuffer) -> usize {
    f.pixels
        .iter()
        .filter(|p| p.color[0] != 0 || p.color[1] != 0 || p.color[2] != 0)
        .count()
}
#[test]
fn bias_changes_clip_coverage_in_correct_direction_and_fog_is_visible() {
    let cpu = SoftwareBackend::new(fixture::W, fixture::H);
    for ortho in [false, true] {
        for far in [false, true] {
            for frame in [4, 12, 19] {
                let neg = render(&cpu, ortho, far, frame, -0.001, false);
                let zero = render(&cpu, ortho, far, frame, 0., false);
                let pos = render(&cpu, ortho, far, frame, 0.001, false);
                let (a, b, c) = (visible(&neg), visible(&zero), visible(&pos));
                eprintln!("ortho={ortho} far={far} frame={frame} neg={a} zero={b} pos={c}");
                assert!(b > 100 && b < 16000, "nontrivial clipping");
                if far {
                    assert!(a > b && b > c, "far clip order {a} {b} {c}");
                } else {
                    assert!(a < b && b < c, "near clip order {a} {b} {c}");
                }
                assert!(a.abs_diff(c) > 500, "bias must visibly alter clip coverage");
                let fog = render(&cpu, ortho, far, frame, 0., true);
                let changed = zero
                    .pixels
                    .iter()
                    .zip(&fog.pixels)
                    .filter(|(x, y)| x.color != y.color)
                    .count();
                assert!(changed > 100, "fog must actually affect geometry");
            }
        }
    }
}
#[test]
fn cpu_depth_mode_ignores_bias_even_when_plane_clips() {
    use nova3d::{Backend, RenderMode};
    let mut cpu = SoftwareBackend::new(fixture::W, fixture::H);
    cpu.mode = RenderMode::Depth;
    for ortho in [false, true] {
        for far in [false, true] {
            for frame in [0, 12, 23] {
                let (s, c) = fixture::scene(ortho, far, frame, 0.);
                let reference = cpu.render_scene(&s, &c);
                for bias in [-0.001, 0.001] {
                    let (s, c) = fixture::scene(ortho, far, frame, bias);
                    let out = cpu.render_scene(&s, &c);
                    assert_eq!(
                        reference.hash(),
                        out.hash(),
                        "ortho={ortho} far={far} frame={frame}"
                    );
                    assert_eq!(
                        reference
                            .pixels
                            .iter()
                            .map(|p| p.depth.to_bits())
                            .collect::<Vec<_>>(),
                        out.pixels
                            .iter()
                            .map(|p| p.depth.to_bits())
                            .collect::<Vec<_>>()
                    );
                }
            }
        }
    }
}
#[cfg(feature = "gpu")]
#[test]
#[ignore = "requires wgpu adapter; tolerance describes this scene, not universal parity"]
fn clipping_and_fog_match_cpu_across_projections_and_biases() {
    use nova3d::gpu_backend::GpuBackend;
    let cpu = SoftwareBackend::new(fixture::W, fixture::H);
    let gpu = GpuBackend::new(fixture::W, fixture::H).unwrap();
    eprintln!("adapter={}", gpu.adapter_info);
    for ortho in [false, true] {
        for far in [false, true] {
            for bias in fixture::BIASES {
                for fog in [false, true] {
                    for frame in [0, 4, 8, 12, 16, 19, 23] {
                        let (scene, cam) = fixture::scene(ortho, far, frame, bias);
                        let a = cpu.render_scene_with_effects(
                            &scene,
                            &cam,
                            RetroSettings::default(),
                            fixture::fog(fog),
                        );
                        let b = gpu.render_with_effects(
                            &scene,
                            &cam,
                            RetroSettings::default(),
                            fixture::fog(fog),
                        );
                        let mut sum = 0u64;
                        let mut mismatch = 0usize;
                        let mut high = 0usize;
                        for (x, y) in a.pixels.iter().zip(&b.pixels) {
                            let xa = x.color[0] != 0 || x.color[1] != 0 || x.color[2] != 0;
                            let ya = y.color[0] != 0 || y.color[1] != 0 || y.color[2] != 0;
                            mismatch += usize::from(xa != ya);
                            let d = [
                                x.color[0].abs_diff(y.color[0]),
                                x.color[1].abs_diff(y.color[1]),
                                x.color[2].abs_diff(y.color[2]),
                            ];
                            sum += d.iter().map(|&v| u64::from(v)).sum::<u64>();
                            high += usize::from(*d.iter().max().unwrap() > 24);
                        }
                        let mean = sum as f64 / (fixture::W * fixture::H * 3) as f64;
                        eprintln!("ortho={ortho} far={far} bias={bias} fog={fog} frame={frame} mean={mean:.6} coverage={mismatch} high={high}");
                        assert!(mean < 0.5 && mismatch < 100 && high < 100);
                    }
                }
            }
        }
    }
}
