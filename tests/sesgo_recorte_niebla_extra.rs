//! Additional depth, fog, normalization, and nonempty shadow checks.
#[path = "../examples/sesgo_recorte_shared/mod.rs"]
mod fixture;
use nova3d::{retro_style::RetroSettings, SoftwareBackend};
#[test]
fn perspective_far_bias_changes_depth_and_can_change_fog_without_changing_surface_color() {
    let cpu = SoftwareBackend::new(fixture::W, fixture::H);
    let make = |bias, fog| {
        let (s, c) = fixture::scene(false, true, 12, bias);
        cpu.render_scene_with_effects(&s, &c, RetroSettings::default(), fixture::fog(fog))
    };
    let (n, p, nf, pf) = (
        make(-0.001, false),
        make(0.001, false),
        make(-0.001, true),
        make(0.001, true),
    );
    let mut checked = 0;
    let mut fog_changed = 0;
    for (((a, b), fa), fb) in n
        .pixels
        .iter()
        .zip(&p.pixels)
        .zip(&nf.pixels)
        .zip(&pf.pixels)
    {
        if a.depth < 1.0 && b.depth < 1.0 && a.color == b.color {
            assert!(
                ((b.depth - a.depth) - 0.002).abs() < 0.000002,
                "biased depth difference"
            );
            checked += 1;
            if fa.color != fb.color {
                fog_changed += 1;
            }
        }
    }
    eprintln!("shared visible pixels={checked} changed by fog alone={fog_changed}");
    assert!(checked > 500 && fog_changed > 100);
}
#[test]
fn rendered_nonfinite_and_clamped_values_match_effective_bias_cpu() {
    let cpu = SoftwareBackend::new(fixture::W, fixture::H);
    for ortho in [false, true] {
        for far in [false, true] {
            for (input, expected) in [
                (f32::NAN, 0.),
                (f32::INFINITY, 0.),
                (f32::NEG_INFINITY, 0.),
                (-3., -0.001),
                (3., 0.001),
            ] {
                let (s, c) = fixture::scene(ortho, far, 12, input);
                let (t, d) = fixture::scene(ortho, far, 12, expected);
                let a = cpu.render_scene_with_effects(
                    &s,
                    &c,
                    RetroSettings::default(),
                    fixture::fog(true),
                );
                let b = cpu.render_scene_with_effects(
                    &t,
                    &d,
                    RetroSettings::default(),
                    fixture::fog(true),
                );
                assert_eq!(a.hash(), b.hash());
                assert_eq!(
                    a.pixels
                        .iter()
                        .map(|p| p.depth.to_bits())
                        .collect::<Vec<_>>(),
                    b.pixels
                        .iter()
                        .map(|p| p.depth.to_bits())
                        .collect::<Vec<_>>()
                );
            }
        }
    }
}
#[cfg(feature = "gpu")]
#[test]
#[ignore = "requires wgpu adapter"]
fn gpu_clamps_rendered_bias_and_shadow_maps_ignore_camera_bias_without_empty_map() {
    use nova3d::gpu_backend::GpuBackend;
    let gpu = GpuBackend::new(fixture::W, fixture::H).unwrap();
    eprintln!("adapter={}", gpu.adapter_info);
    for ortho in [false, true] {
        for far in [false, true] {
            for (input, expected) in [
                (f32::NAN, 0.),
                (f32::INFINITY, 0.),
                (f32::NEG_INFINITY, 0.),
                (-3., -0.001),
                (3., 0.001),
            ] {
                let (s, c) = fixture::scene(ortho, far, 12, input);
                let (t, d) = fixture::scene(ortho, far, 12, expected);
                let a =
                    gpu.render_with_effects(&s, &c, RetroSettings::default(), fixture::fog(true));
                let b =
                    gpu.render_with_effects(&t, &d, RetroSettings::default(), fixture::fog(true));
                assert_eq!(a.hash(), b.hash());
            }
            let (s, c) = fixture::scene(ortho, far, 12, 0.);
            gpu.render_shadow_map_on_gpu(
                &s,
                c.view_projection(),
                fixture::W,
                fixture::H,
                0.003,
                3,
                0.5,
            );
            let base = gpu.read_current_shadow_map().unwrap();
            let filled = base.iter().filter(|&&v| v < 1.).count();
            eprintln!("ortho={ortho} far={far} shadow pixels={filled}");
            assert!(filled > 500, "map must not be empty");
            for bias in [-0.001, 0.001] {
                let (s, c) = fixture::scene(ortho, far, 12, bias);
                gpu.render_shadow_map_on_gpu(
                    &s,
                    c.view_projection(),
                    fixture::W,
                    fixture::H,
                    0.003,
                    3,
                    0.5,
                );
                let other = gpu.read_current_shadow_map().unwrap();
                assert_eq!(
                    base, other,
                    "camera bias must not change the light depth pass"
                );
            }
        }
    }
}
