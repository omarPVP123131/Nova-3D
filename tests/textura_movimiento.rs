//! Isolated moving-texture checks; GPU test requires an explicit adapter run.
#[path = "../examples/textura_movimiento_shared/mod.rs"]
mod fixture;
use nova3d::texture::{FilterMode, TextureQuality};
use nova3d::{retro_style::RetroSettings, SoftwareBackend};

#[test]
fn moving_scenes_are_deterministic_nonempty_and_really_change() {
    let cpu = SoftwareBackend::new(fixture::W, fixture::H);
    for case in fixture::CASES {
        let texture = fixture::texture(case);
        for filter in [FilterMode::Nearest, FilterMode::Bilinear] {
            for mipmaps in [false, true] {
                let quality = TextureQuality {
                    mipmaps,
                    anisotropic_4x: false,
                };
                let render = |i| {
                    let (s, c) = fixture::scene(case, i, filter, &texture);
                    cpu.render_scene_with_texture_quality(
                        &s,
                        &c,
                        RetroSettings::default(),
                        Default::default(),
                        quality,
                    )
                };
                let first = render(0);
                let repeat = render(0);
                let last = render(fixture::FRAMES - 1);
                assert_eq!(first.hash(), repeat.hash());
                assert!(
                    first
                        .pixels
                        .iter()
                        .filter(|p| p.color[0] > 10 || p.color[1] > 10 || p.color[2] > 10)
                        .count()
                        > 500
                );
                assert_ne!(
                    first.hash(),
                    last.hash(),
                    "case={case} filter={filter:?} mips={mipmaps}"
                );
            }
        }
    }
}

#[cfg(feature = "gpu")]
#[test]
#[ignore = "requires a wgpu adapter; tight thresholds characterize tested adapters, not universal parity"]
fn mip_lod_difference_is_bounded_inside_test_scenes() {
    use nova3d::{gpu_backend::GpuBackend, Color, Material};
    let cpu = SoftwareBackend::new(fixture::W, fixture::H);
    let gpu = GpuBackend::new(fixture::W, fixture::H).unwrap();
    eprintln!("adapter {}", gpu.adapter_info);
    let quality = TextureQuality {
        mipmaps: true,
        anisotropic_4x: false,
    };
    gpu.set_texture_quality(quality);
    for (case, filter, frames) in [
        ("distancia", FilterMode::Nearest, vec![8, 9, 11, 12]),
        ("distancia", FilterMode::Bilinear, vec![0, 6, 12, 18, 23]),
        ("uv_repetida", FilterMode::Bilinear, vec![0, 6, 12, 18, 23]),
    ] {
        let texture = fixture::texture(case);
        for i in frames {
            let (mut scene, cam) = fixture::scene(case, i, filter, &texture);
            let a = cpu.render_scene_with_texture_quality(
                &scene,
                &cam,
                RetroSettings::default(),
                Default::default(),
                quality,
            );
            let b =
                gpu.render_with_effects(&scene, &cam, RetroSettings::default(), Default::default());
            scene.objects[0].material = Material::matte(Color::WHITE);
            let mask_a = cpu.render_scene_with_texture_quality(
                &scene,
                &cam,
                RetroSettings::default(),
                Default::default(),
                quality,
            );
            let mask_b =
                gpu.render_with_effects(&scene, &cam, RetroSettings::default(), Default::default());
            let mut n = 0usize;
            let mut sum = 0u64;
            let mut high = 0usize;
            let w = fixture::W as usize;
            let h = fixture::H as usize;
            for y in 1..h - 1 {
                for x in 1..w - 1 {
                    let interior = (-1..=1).all(|dy| {
                        (-1..=1).all(|dx| {
                            let j = ((y as isize + dy) * w as isize + x as isize + dx) as usize;
                            mask_a.pixels[j].color[0] > 127 && mask_b.pixels[j].color[0] > 127
                        })
                    });
                    if interior {
                        let j = y * w + x;
                        n += 1;
                        let ds = [
                            a.pixels[j].color[0].abs_diff(b.pixels[j].color[0]),
                            a.pixels[j].color[1].abs_diff(b.pixels[j].color[1]),
                            a.pixels[j].color[2].abs_diff(b.pixels[j].color[2]),
                        ];
                        sum += ds.iter().map(|&v| v as u64).sum::<u64>();
                        high += usize::from(*ds.iter().max().unwrap() > 24);
                    }
                }
            }
            let mean = sum as f64 / (3 * n) as f64;
            eprintln!("{case} {filter:?} frame={i} interior={n} mean={mean:.4} high={high}");
            assert!(
                n > 500 && mean < 2.5 && high < 100,
                "{case} {filter:?} frame={i} mean={mean} high={high}"
            );
        }
    }
}
