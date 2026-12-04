//! Combined color/depth capture. GPU tests require an actual wgpu adapter.
#![cfg(feature = "gpu")]
#[path = "../examples/sesgo_recorte_shared/mod.rs"]
mod fixture;
use nova3d::{gpu_backend::GpuBackend, retro_style::RetroSettings, Scene, SoftwareBackend};

#[test]
#[ignore = "requires wgpu adapter"]
fn combined_capture_matches_separate_gpu_and_cpu_in_clipping_retro_and_fog() {
    for (w, h) in [(257, 193), (64, 48)] {
        let gpu = GpuBackend::new(w, h).unwrap();
        let cpu = SoftwareBackend::new(w, h);
        eprintln!("adapter={} dimensions={w}x{h}", gpu.adapter_info);
        for ortho in [false, true] {
            for far in [false, true] {
                for bias in fixture::BIASES {
                    for fog in [false, true] {
                        for snap in [0., 3.] {
                            let settings = RetroSettings {
                                vertex_snap: snap,
                                color_bits: if snap == 0. { 0 } else { 5 },
                                dither: snap != 0.,
                            };
                            let (scene, cam) = fixture::scene(ortho, far, 12, bias);
                            let f = fixture::fog(fog);
                            let old = gpu.render_with_effects(&scene, &cam, settings, f);
                            let depth = gpu.render_depth_readback(&scene, &cam, settings).unwrap();
                            let combined = gpu
                                .render_effects_with_depth(&scene, &cam, settings, f)
                                .unwrap();
                            let reference =
                                cpu.render_scene_with_effects(&scene, &cam, settings, f);
                            assert_eq!(combined.width, w);
                            assert_eq!(combined.height, h);
                            assert_eq!(combined.pixels.len(), (w * h) as usize);
                            assert_eq!(old.hash(), combined.hash(), "same GPU color pass");
                            let (mut common, mut mismatch, mut maxd, mut rgb_sum) =
                                (0usize, 0usize, 0f32, 0u64);
                            for (((g, &d), c), a) in combined
                                .pixels
                                .iter()
                                .zip(&depth)
                                .zip(&old.pixels)
                                .zip(&reference.pixels)
                            {
                                assert_eq!(g.color, c.color);
                                assert_eq!(g.depth.to_bits(), d.to_bits());
                                assert!(g.depth.is_finite() && (0.0..=1.0).contains(&g.depth));
                                let (ga, ca) = (g.depth < 1.0, a.depth < 1.0);
                                mismatch += usize::from(ga != ca);
                                if ga && ca {
                                    common += 1;
                                    maxd = maxd.max((g.depth - a.depth).abs());
                                }
                                rgb_sum += (0..3)
                                    .map(|i| u64::from(g.color[i].abs_diff(a.color[i])))
                                    .sum::<u64>();
                            }
                            let mean = rgb_sum as f64 / (w * h * 3) as f64;
                            eprintln!("ortho={ortho} far={far} bias={bias} fog={fog} snap={snap} common={common} mismatch={mismatch} depth_max={maxd} rgb_mean={mean}");
                            assert!(common > 20 && mismatch <= 60 && maxd < 0.00003 && mean < 1.0);
                        }
                    }
                }
            }
        }
        let (_, cam) = fixture::scene(false, false, 12, 0.);
        let empty = gpu
            .render_effects_with_depth(
                &Scene::new(),
                &cam,
                RetroSettings::default(),
                fixture::fog(false),
            )
            .unwrap();
        assert!(
            empty.pixels.iter().all(|p| p.depth == 1.0),
            "must clear both planes after draw"
        );
    }
}

#[test]
#[ignore = "requires wgpu adapter"]
fn captures_follow_state_changes_and_fog_does_not_change_depth() {
    let gpu = GpuBackend::new(257, 193).unwrap();
    let settings = RetroSettings::default();
    let (scene, cam) = fixture::scene(false, true, 12, 0.);
    let nofog = gpu
        .render_effects_with_depth(&scene, &cam, settings, fixture::fog(false))
        .unwrap();
    let fog = gpu
        .render_effects_with_depth(&scene, &cam, settings, fixture::fog(true))
        .unwrap();
    let mut affected = 0;
    for (a, b) in nofog.pixels.iter().zip(&fog.pixels) {
        assert_eq!(a.depth.to_bits(), b.depth.to_bits());
        affected += usize::from(a.color != b.color);
    }
    assert!(affected > 1000);
    let (other, cam2) = fixture::scene(false, false, 4, 0.001);
    let next = gpu
        .render_effects_with_depth(&other, &cam2, settings, fixture::fog(false))
        .unwrap();
    assert_ne!(next.hash(), nofog.hash());
    let changed = next
        .pixels
        .iter()
        .zip(&nofog.pixels)
        .filter(|(a, b)| a.depth.to_bits() != b.depth.to_bits())
        .count();
    eprintln!(
        "adapter={} pixels fogged={affected} depth state changes={changed}",
        gpu.adapter_info
    );
    assert!(changed > 1000);
}

#[path = "../examples/shadow_shared/mod.rs"]
mod shadow_fixture;
#[test]
#[ignore = "requires wgpu adapter"]
fn combined_capture_keeps_shadowed_color_and_main_depth() {
    use nova3d::gpu_backend::GpuCullMode;
    let (mut scene, cam) = shadow_fixture::scene();
    let lc = shadow_fixture::light_camera(&mut scene, 0.3);
    let gpu = GpuBackend::new(257, 193).unwrap();
    let settings = RetroSettings {
        vertex_snap: 2.,
        color_bits: 5,
        dither: true,
    };
    let fog = fixture::fog(true);
    let unshadowed = gpu
        .render_effects_with_depth(&scene, &cam, settings, fog)
        .unwrap();
    gpu.set_validated_static_scene(&scene, 1);
    gpu.render_shadow_map_on_gpu(
        &scene,
        lc.view_projection(),
        shadow_fixture::MAP,
        shadow_fixture::MAP,
        shadow_fixture::BIAS,
        shadow_fixture::PCF,
        shadow_fixture::DARKNESS,
    );
    let map = gpu.read_current_shadow_map().unwrap();
    assert!(map.iter().filter(|&&d| d < 1.).count() > 100);
    for culling in [GpuCullMode::Off, GpuCullMode::BackCcw] {
        gpu.set_backface_culling(culling);
        let combined = gpu
            .render_effects_with_depth(&scene, &cam, settings, fog)
            .unwrap();
        let normal = gpu.render_with_effects(&scene, &cam, settings, fog);
        let depth = gpu.render_depth_readback(&scene, &cam, settings).unwrap();
        assert_eq!(combined.hash(), normal.hash());
        assert!(combined
            .pixels
            .iter()
            .zip(&depth)
            .all(|(a, b)| a.depth.to_bits() == b.to_bits()));
        if matches!(culling, GpuCullMode::Off) {
            let altered = combined
                .pixels
                .iter()
                .zip(&unshadowed.pixels)
                .filter(|(a, b)| a.color != b.color)
                .count();
            eprintln!(
                "adapter={} shadowed color pixels={altered}",
                gpu.adapter_info
            );
            assert!(altered > 20);
        }
    }
}

#[test]
#[ignore = "requires wgpu adapter"]
fn moving_occluder_returns_matching_color_and_depth_from_each_frame() {
    use nova3d::{math::Vec3, Transform};
    let (mut scene, cam) = shadow_fixture::scene();
    let cpu = SoftwareBackend::new(320, 240);
    let gpu = GpuBackend::new(320, 240).unwrap();
    let settings = RetroSettings {
        vertex_snap: 0.,
        color_bits: 5,
        dither: true,
    };
    let fog = fixture::fog(true);
    let mut frames_high = 0;
    for i in 0..24 {
        scene.objects[1].transform =
            Transform::at(Vec3::new(-1.5 + 3.0 * i as f32 / 23., 1.25, 0.))
                .with_scale(Vec3::new(1.8, 2.5, 1.8))
                .to_matrix();
        let actual = gpu
            .render_effects_with_depth(&scene, &cam, settings, fog)
            .unwrap();
        let old = gpu.render_with_effects(&scene, &cam, settings, fog);
        let depth = gpu.render_depth_readback(&scene, &cam, settings).unwrap();
        let reference = cpu.render_scene_with_effects(&scene, &cam, settings, fog);
        assert_eq!(actual.hash(), old.hash());
        let (mut common, mut diff) = (0, 0);
        for ((a, d), c) in actual.pixels.iter().zip(&depth).zip(&reference.pixels) {
            assert_eq!(a.depth.to_bits(), d.to_bits());
            if a.depth < 1. && c.depth < 1. {
                common += 1;
                diff += usize::from((a.depth - c.depth).abs() > 0.00001);
            }
        }
        if diff > 0 {
            frames_high += 1;
        }
        assert!(
            common > 40000 && diff <= 8,
            "frame {i} has {diff} differences in {common} common pixels"
        );
    }
    eprintln!(
        "adapter={} frames with depth delta > 1e-5: {frames_high}/24",
        gpu.adapter_info
    );
}
