#[path = "../examples/materiales_shared/mod.rs"]
mod fixture;
use nova3d::retro_style::RetroSettings;
use nova3d::texture::{FilterMode, TextureSettings};
use nova3d::{Backend, Color, SoftwareBackend, Texture};
fn differences(a: &nova3d::Framebuffer, b: &nova3d::Framebuffer) -> usize {
    a.pixels
        .iter()
        .zip(&b.pixels)
        .filter(|(x, y)| (0..3).any(|i| x.color[i].abs_diff(y.color[i]) > 8))
        .count()
}
fn scene(filter: FilterMode) -> (nova3d::Scene, nova3d::Camera) {
    let (mut s, c) = fixture::scene(filter);
    s.objects[0].material.diffuse_texture =
        Some(Texture::checker(128, 128, Color::WHITE, Color::BLACK));
    (s, c)
}
#[test]
fn opt_in_changes_minification_and_default_is_unchanged_with_clipping_and_msaa() {
    for filter in [FilterMode::Nearest, FilterMode::Bilinear] {
        let (s, mut c) = scene(filter);
        c.near = 0.7;
        for msaa in [1, 2] {
            let mut cpu = SoftwareBackend::new(128, 96);
            cpu.msaa = msaa;
            let old = cpu.render_scene(&s, &c);
            let off = cpu.render_scene_with_texture_settings(
                &s,
                &c,
                RetroSettings::default(),
                Default::default(),
                TextureSettings { mipmaps: false },
            );
            let on = cpu.render_scene_with_texture_settings(
                &s,
                &c,
                RetroSettings::default(),
                Default::default(),
                TextureSettings { mipmaps: true },
            );
            assert_eq!(differences(&old, &off), 0);
            assert!(
                differences(&off, &on) > 100,
                "filter={filter:?} msaa={msaa}"
            );
        }
    }
}
#[cfg(feature = "gpu")]
#[test]
#[ignore = "requires wgpu adapter"]
fn mipmaps_match_gpu_in_scene_and_invalidate_on_edit() {
    use nova3d::gpu_backend::GpuBackend;
    let gpu = GpuBackend::new(128, 96).unwrap();
    let mut cpu = SoftwareBackend::new(128, 96);
    eprintln!("adapter={}", gpu.adapter_info);
    for filter in [FilterMode::Nearest, FilterMode::Bilinear] {
        let (mut s, mut c) = scene(filter);
        let lc = fixture::light_camera(&mut s, 0.);
        fixture::configure_cpu(&mut cpu, fixture::cpu_map(&s, &lc), &lc);
        gpu.render_shadow_map_on_gpu(
            &s,
            lc.view_projection(),
            fixture::MAP,
            fixture::MAP,
            fixture::BIAS,
            fixture::PCF,
            fixture::DARKNESS,
        );
        for movement in [0., -0.13] {
            c.position.z = 6. + movement;
            c.target.z = -8. + movement;
            for on in [false, true] {
                gpu.set_texture_settings(TextureSettings { mipmaps: on });
                let a = cpu.render_scene_with_texture_settings(
                    &s,
                    &c,
                    RetroSettings::classic(),
                    fixture::fog(),
                    TextureSettings { mipmaps: on },
                );
                let b = gpu.render_with_effects(&s, &c, RetroSettings::classic(), fixture::fog());
                let sum: u64 = a
                    .pixels
                    .iter()
                    .zip(&b.pixels)
                    .map(|(a, b)| {
                        (0..3)
                            .map(|j| a.color[j].abs_diff(b.color[j]) as u64)
                            .sum::<u64>()
                    })
                    .sum();
                let err = sum as f64 / (128. * 96. * 3.);
                eprintln!("{filter:?} on={on} movement={movement} err={err:.4}");
                assert!(err < 5.);
            }
        }
        gpu.set_texture_settings(TextureSettings { mipmaps: true });
        let before = gpu.render_with_effects(&s, &c, RetroSettings::default(), fixture::fog());
        s.objects[0]
            .material
            .diffuse_texture
            .as_mut()
            .unwrap()
            .pixels_mut()
            .fill([255, 0, 0, 255]);
        let after = gpu.render_with_effects(&s, &c, RetroSettings::default(), fixture::fog());
        let ca = cpu.render_scene_with_texture_settings(
            &s,
            &c,
            RetroSettings::default(),
            fixture::fog(),
            TextureSettings { mipmaps: true },
        );
        assert!(differences(&before, &after) > 300);
        assert!(differences(&ca, &after) < 500);
    }
}
