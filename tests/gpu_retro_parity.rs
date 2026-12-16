//! Explicit offscreen tests: cargo test --features gpu --test gpu_retro_parity -- --ignored --test-threads=1
#![cfg(feature = "gpu")]
use nova3d::gpu_backend::GpuBackend;
use nova3d::retro_style::{apply_color_settings, RetroSettings};
use nova3d::{Backend, Color, Scene, SoftwareBackend};

const W: u32 = 96;
const H: u32 = 72;
fn example() -> (Scene, nova3d::Camera) {
    nova3d::showcase::showcase_scene(W as f32 / H as f32)
}
fn colors(f: &nova3d::Framebuffer) -> Vec<[u8; 4]> {
    f.pixels.iter().map(|p| p.color).collect()
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn gpu_color_pass_equals_cpu_reference_on_identical_pixels() {
    let gpu = GpuBackend::new(W, H).expect("adapter required");
    eprintln!("adapter: {}", gpu.adapter_info);
    let (mut scene, cam) = example();
    scene.background = Color::new(0.233, 0.387, 0.592, 1.0);
    let raw = gpu.render_scene(&scene, &cam);
    let clean = gpu.render_with_retro(&scene, &cam, RetroSettings::default());
    assert_eq!(
        colors(&raw),
        colors(&clean),
        "clean GPU post pass changed pixels"
    );
    for bits in [1, 3, 5, 7] {
        for dither in [false, true] {
            let cfg = RetroSettings {
                vertex_snap: 0.0,
                color_bits: bits,
                dither,
            };
            let mut reference = gpu.render_scene(&scene, &cam);
            apply_color_settings(&mut reference, cfg);
            let actual = gpu.render_with_retro(&scene, &cam, cfg);
            assert_eq!(
                colors(&reference),
                colors(&actual),
                "color pass mismatch bits={bits} dither={dither}"
            );
        }
    }
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn snap_changes_gpu_geometry_and_invalid_settings_are_clean() {
    let gpu = GpuBackend::new(W, H).unwrap();
    let (scene, cam) = example();
    let clean = gpu.render_scene(&scene, &cam);
    let invalid = gpu.render_with_retro(
        &scene,
        &cam,
        RetroSettings {
            vertex_snap: f32::NAN,
            color_bits: 255,
            dither: true,
        },
    );
    assert_eq!(colors(&clean), colors(&invalid));
    let snap = gpu.render_with_retro(
        &scene,
        &cam,
        RetroSettings {
            vertex_snap: 4.0,
            ..RetroSettings::default()
        },
    );
    assert_ne!(
        colors(&clean),
        colors(&snap),
        "snapping must actually change geometry"
    );
    gpu.set_static_scene(&scene, scene.objects.len());
    let static_snap = gpu.render_with_retro(
        &scene,
        &cam,
        RetroSettings {
            vertex_snap: 4.0,
            ..RetroSettings::default()
        },
    );
    assert_eq!(
        colors(&snap),
        colors(&static_snap),
        "static geometry must use same retro vertex shader"
    );
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn cpu_gpu_show_same_basic_scene_with_comparable_coverage() {
    let gpu = GpuBackend::new(W, H).unwrap();
    let cpu = SoftwareBackend::new(W, H);
    let (scene, cam) = example();
    for snap in [0.0, 1.0] {
        let cfg = RetroSettings {
            vertex_snap: snap,
            ..RetroSettings::classic()
        };
        let a = cpu.render_scene_with_retro(&scene, &cam, cfg);
        let b = gpu.render_with_retro(&scene, &cam, cfg);
        let mut abs_sum = 0u64;
        for (pa, pb) in a.pixels.iter().zip(&b.pixels) {
            for c in 0..3 {
                abs_sum += (i32::from(pa.color[c]) - i32::from(pb.color[c])).unsigned_abs() as u64;
            }
        }
        let mean = abs_sum as f64 / (W * H * 3) as f64;
        eprintln!("snap={snap}, mean RGB error={mean:.3} / 255");
        assert!(mean < 35.0, "scene comparison exceeded tolerance: {mean}");
    }
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn view_target_rejects_unsupported_format_and_zero_size() {
    let gpu = GpuBackend::new(W, H).unwrap();
    let (scene, cam) = example();
    let input = gpu.create_intermediate_color(W, H);
    let out = gpu.create_intermediate_color(W, H);
    assert!(gpu
        .render_retro_to_views(
            &scene,
            &cam,
            &input,
            &gpu.depth_view,
            &out,
            wgpu::TextureFormat::Rgba8UnormSrgb,
            W,
            H,
            RetroSettings::classic()
        )
        .is_err());
    assert!(gpu
        .render_retro_to_views(
            &scene,
            &cam,
            &input,
            &gpu.depth_view,
            &out,
            wgpu::TextureFormat::Rgba8Unorm,
            0,
            H,
            RetroSettings::classic()
        )
        .is_err());
    gpu.render_retro_to_views(
        &scene,
        &cam,
        &input,
        &gpu.depth_view,
        &out,
        wgpu::TextureFormat::Rgba8Unorm,
        W,
        H,
        RetroSettings::classic(),
    )
    .unwrap();
    gpu.wait_idle();
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn snap_tracks_cpu_gpu_over_multiple_camera_positions() {
    let gpu = GpuBackend::new(W, H).unwrap();
    let cpu = SoftwareBackend::new(W, H);
    let (scene, original) = example();
    for offset in [-0.08f32, -0.04, 0.0, 0.04, 0.08] {
        let mut camera = original.clone();
        camera.position.x += offset;
        for snap in [0.0, 1.0, 2.0] {
            let cfg = RetroSettings {
                vertex_snap: snap,
                ..RetroSettings::classic()
            };
            let a = cpu.render_scene_with_retro(&scene, &camera, cfg);
            let b = gpu.render_with_retro(&scene, &camera, cfg);
            let err: u64 = a
                .pixels
                .iter()
                .zip(&b.pixels)
                .map(|(x, y)| {
                    (0..3)
                        .map(|i| {
                            (i32::from(x.color[i]) - i32::from(y.color[i])).unsigned_abs() as u64
                        })
                        .sum::<u64>()
                })
                .sum();
            let mean = err as f64 / (W * H * 3) as f64;
            eprintln!("offset={offset} snap={snap} mean={mean:.4}");
            assert!(
                mean < 3.0,
                "camera offset {offset} snap {snap} mean {mean} exceeds tolerance"
            );
        }
    }
}
