#![cfg(feature = "gpu")]
use nova3d::fog::FogSettings;
use nova3d::gpu_backend::GpuBackend;
use nova3d::retro_style::RetroSettings;
use nova3d::{Backend, Color, SoftwareBackend};
fn config() -> FogSettings {
    FogSettings {
        enabled: true,
        color: Color::rgb(0.56, 0.62, 0.66),
        start: 2.,
        end: 14.,
        opacity: 0.8,
    }
}
fn colors(f: &nova3d::Framebuffer) -> Vec<[u8; 4]> {
    f.pixels.iter().map(|p| p.color).collect()
}
#[test]
#[ignore = "requires wgpu adapter"]
fn distance_lighting_projection_and_retro_match_cpu() {
    let (w, h) = (96, 72);
    let gpu = GpuBackend::new(w, h).unwrap();
    eprintln!("adapter: {}", gpu.adapter_info);
    let cpu = SoftwareBackend::new(w, h);
    let (mut scene, original) = nova3d::showcase::showcase_scene(w as f32 / h as f32);
    for ortho in [false, true] {
        for shift in [0., 3., 8.] {
            for light in [0.3, 1.0] {
                let mut cam = original.clone();
                cam.position =
                    cam.target + (original.position - original.target) * (1.0 + shift / 8.5);
                cam.near = 0.5;
                cam.far = 60.;
                if ortho {
                    cam.ortho = Some((-8., 8., -6., 6.));
                }
                if let nova3d::Light::Ambient { intensity, .. } = &mut scene.lights[0] {
                    *intensity = light;
                }
                for retro in [RetroSettings::default(), RetroSettings::classic()] {
                    let a = cpu.render_scene_with_effects(&scene, &cam, retro, config());
                    let b = gpu.render_with_effects(&scene, &cam, retro, config());
                    let err: u64 = a
                        .pixels
                        .iter()
                        .zip(&b.pixels)
                        .map(|(x, y)| {
                            (0..3)
                                .map(|i| {
                                    i32::from(x.color[i]).abs_diff(i32::from(y.color[i])) as u64
                                })
                                .sum::<u64>()
                        })
                        .sum();
                    let mean = err as f64 / (w * h * 3) as f64;
                    eprintln!(
                        "ortho={ortho} shift={shift} light={light} bits={} mean={mean:.4}/255",
                        retro.color_bits
                    );
                    assert!(mean < 3., "{mean}");
                    assert_ne!(
                        colors(&b),
                        colors(&gpu.render_with_effects(
                            &scene,
                            &cam,
                            retro,
                            FogSettings::default()
                        )),
                        "fog must change image"
                    );
                }
            }
        }
    }
}
#[test]
#[ignore = "requires wgpu adapter"]
fn disabled_invalid_and_background_are_consistent() {
    let gpu = GpuBackend::new(64, 48).unwrap();
    let (scene, cam) = nova3d::showcase::showcase_scene(4. / 3.);
    let cfg = RetroSettings::default();
    let clean = gpu.render_scene(&scene, &cam);
    for fog in [
        FogSettings::default(),
        FogSettings {
            end: 2.,
            ..config()
        },
        FogSettings {
            opacity: f32::NAN,
            ..config()
        },
    ] {
        assert_eq!(
            colors(&clean),
            colors(&gpu.render_with_effects(&scene, &cam, cfg, fog))
        );
    }
    let fog = gpu.render_with_effects(&scene, &cam, cfg, config());
    let cpu = SoftwareBackend::new(64, 48).render_scene(&scene, &cam);
    for (i, p) in cpu.pixels.iter().enumerate() {
        if p.depth == 1. {
            assert_eq!(clean.pixels[i].color, fog.pixels[i].color);
        }
    }
}
#[test]
#[ignore = "requires wgpu adapter"]
fn gpu_fog_matches_analytic_distance_on_interior_pixels() {
    use nova3d::fog::view_distance;
    let (w, h) = (128, 96);
    let gpu = GpuBackend::new(w, h).unwrap();
    let cpu = SoftwareBackend::new(w, h);
    let (scene, mut camera) = nova3d::showcase::showcase_scene(w as f32 / h as f32);
    camera.near = 0.5;
    camera.far = 60.;
    for ortho in [false, true] {
        camera.ortho = if ortho {
            Some((-8., 8., -6., 6.))
        } else {
            None
        };
        let reference = cpu.render_scene(&scene, &camera);
        let clean = gpu.render_scene(&scene, &camera);
        let fog = config();
        let actual = gpu.render_with_effects(&scene, &camera, RetroSettings::default(), fog);
        let mut compared = 0;
        let mut changed = 0;
        let mut min = f32::INFINITY;
        let mut max = 0f32;
        for (idx, p) in reference.pixels.iter().enumerate() {
            if p.depth >= 1.0 || (0..3).any(|c| p.color[c].abs_diff(clean.pixels[idx].color[c]) > 1)
            {
                continue;
            }
            let d = view_distance(p.depth, &camera);
            let t = ((d - fog.start) / (fog.end - fog.start)).clamp(0., 1.) * fog.opacity;
            for c in 0..3 {
                let target = [fog.color.r, fog.color.g, fog.color.b][c] * 255.;
                let expected =
                    (clean.pixels[idx].color[c] as f32 * (1. - t) + target * t).round() as i32;
                assert!(
                    (i32::from(actual.pixels[idx].color[c]) - expected).abs() <= 2,
                    "pixel={idx}, distance={d}, channel={c}, expected={expected}, got={}",
                    actual.pixels[idx].color[c]
                );
            }
            if actual.pixels[idx].color != clean.pixels[idx].color {
                changed += 1;
            }
            min = min.min(d);
            max = max.max(d);
            compared += 1;
        }
        eprintln!(
            "ortho={ortho} compared={compared} changed={changed} distances={min:.2}..{max:.2}"
        );
        assert!(compared > 500 && changed > 500 && max - min > 3.);
    }
}
