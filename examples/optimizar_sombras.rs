//! Reproducible uncached/cached comparison with fixed camera.
#[cfg(feature = "gpu")]
mod sombras_multiples_shared;
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("use --features gpu");
}
#[cfg(feature = "gpu")]
mod demo {
    use super::sombras_multiples_shared as fixture;
    use nova3d::light_shadows::{CpuShadowCache, LightShadowSpec, ShadowUpdateStats};
    use nova3d::math::{radians, Vec3};
    use nova3d::retro_style::RetroSettings;
    use nova3d::texture::TextureQuality;
    use nova3d::{gpu_backend::GpuBackend, Camera, Light, Scene, SoftwareBackend};
    use std::{path::Path, time::Instant};
    fn views(scene: &mut Scene, phase: f32) -> Vec<(LightShadowSpec, Camera)> {
        fixture::specs(scene, phase)
            .into_iter()
            .map(|spec| {
                let p = match scene.lights[spec.light_index] {
                    Light::Point { position, .. } => position,
                    _ => unreachable!(),
                };
                let mut c = Camera::new(p, Vec3::new(0., 0.5, 0.), radians(112.), 1.);
                c.near = 0.4;
                c.far = 32.;
                (spec, c)
            })
            .collect()
    }
    fn image_eq(a: &nova3d::Framebuffer, b: &nova3d::Framebuffer) -> bool {
        a.pixels
            .iter()
            .zip(&b.pixels)
            .all(|(x, y)| x.color == y.color)
    }
    fn cfg() -> TextureQuality {
        TextureQuality {
            mipmaps: true,
            anisotropic_4x: false,
        }
    }
    fn move_scene(s: &mut Scene, base: f32, case: &str, frame: usize) -> f32 {
        let phase = if case == "light" {
            -0.8 + frame as f32 * 0.04
        } else {
            0.0
        };
        s.objects[13].transform.m[3] = base
            + if case == "object" {
                frame as f32 * 0.012
            } else {
                0.
            };
        phase
    }
    fn bench(case: &str, backend: &str, cached: bool) {
        let (mut scene, camera) = fixture::scene();
        let base = scene.objects[13].transform.m[3];
        let cpu = SoftwareBackend::new(384, 288);
        let gpu = if backend == "gpu" {
            let g = GpuBackend::new(384, 288).unwrap();
            g.set_texture_quality(cfg());
            Some(g)
        } else {
            None
        };
        let mut cache = CpuShadowCache::new();
        let mut times = Vec::new();
        let mut totals = ShadowUpdateStats::default();
        for i in 0..23 {
            let t = Instant::now();
            let phase = move_scene(&mut scene, base, case, i);
            let stats = if backend == "cpu" {
                if cached {
                    let v = views(&mut scene, phase);
                    let stat = cache.update(&scene, &v).unwrap();
                    std::hint::black_box(
                        cpu.render_scene_with_light_shadows(
                            &scene,
                            &camera,
                            RetroSettings::default(),
                            fixture::fog(),
                            cfg(),
                            cache.maps(),
                        )
                        .unwrap(),
                    );
                    stat
                } else {
                    let maps = fixture::maps(&mut scene, phase);
                    std::hint::black_box(
                        cpu.render_scene_with_light_shadows(
                            &scene,
                            &camera,
                            RetroSettings::default(),
                            fixture::fog(),
                            cfg(),
                            &maps,
                        )
                        .unwrap(),
                    );
                    ShadowUpdateStats {
                        rendered: 2,
                        reused: 0,
                        allocated: 2,
                    }
                }
            } else {
                let specs = fixture::specs(&mut scene, phase);
                let g = gpu.as_ref().unwrap();
                let stat = if cached {
                    g.update_per_light_shadow_maps_cached(&scene, &specs)
                        .unwrap()
                } else {
                    g.render_per_light_shadow_maps_on_gpu(&scene, &specs)
                        .unwrap();
                    ShadowUpdateStats {
                        rendered: 2,
                        reused: 0,
                        allocated: 2,
                    }
                };
                std::hint::black_box(g.render_with_effects(
                    &scene,
                    &camera,
                    RetroSettings::default(),
                    fixture::fog(),
                ));
                stat
            };
            let elapsed = t.elapsed().as_secs_f64() * 1000.;
            if i >= 3 {
                times.push(elapsed);
                totals.rendered += stats.rendered;
                totals.reused += stats.reused;
                totals.allocated += stats.allocated;
            }
        }
        times.sort_by(|a, b| a.total_cmp(b));
        println!("case={case} backend={backend} cached={cached} median_ms={:.3} p90_ms={:.3} maps_rendered={} maps_reused={} textures_or_cpu_depth_vectors_allocated={}",times[10],times[18],totals.rendered,totals.reused,totals.allocated);
    }
    pub fn main() -> Result<(), Box<dyn std::error::Error>> {
        let arg = std::env::args()
            .nth(1)
            .unwrap_or_else(|| "optimizar-sombras".into());
        if arg == "bench" {
            let info = GpuBackend::new(32, 32).map_err(std::io::Error::other)?;
            println!("adapter={} 384x288 two 192x192 shadow maps PCF3 fog=on bilinear+mip, gpu_readback=yes; samples=20 warmup=3; frame includes shadow updates",info.adapter_info);
            drop(info);
            for case in ["static", "light", "object"] {
                for backend in ["cpu", "gpu"] {
                    for cached in [false, true] {
                        bench(case, backend, cached);
                    }
                }
            }
            return Ok(());
        }
        std::fs::create_dir_all(&arg)?;
        let (mut scene, camera) = fixture::scene();
        let cpu = SoftwareBackend::new(384, 288);
        let g0 = GpuBackend::new(384, 288).map_err(std::io::Error::other)?;
        let g1 = GpuBackend::new(384, 288).map_err(std::io::Error::other)?;
        g0.set_texture_quality(cfg());
        g1.set_texture_quality(cfg());
        let mut cache = CpuShadowCache::new();
        println!(
            "adapter={} camera=fixed 20 frames one moving light",
            g1.adapter_info
        );
        for i in 0..20 {
            let phase = -1.2 + 2.4 * i as f32 / 19.;
            let v = views(&mut scene, phase);
            let specs: Vec<_> = v.iter().map(|(s, _)| *s).collect();
            let cs = cache.update(&scene, &v).unwrap();
            let maps = fixture::maps(&mut scene, phase);
            let a = cpu
                .render_scene_with_light_shadows(
                    &scene,
                    &camera,
                    RetroSettings::default(),
                    fixture::fog(),
                    cfg(),
                    &maps,
                )
                .unwrap();
            let b = cpu
                .render_scene_with_light_shadows(
                    &scene,
                    &camera,
                    RetroSettings::default(),
                    fixture::fog(),
                    cfg(),
                    cache.maps(),
                )
                .unwrap();
            assert!(image_eq(&a, &b), "CPU cache differs from forced");
            g0.render_per_light_shadow_maps_on_gpu(&scene, &specs)
                .unwrap();
            let gs = g1
                .update_per_light_shadow_maps_cached(&scene, &specs)
                .unwrap();
            let c =
                g0.render_with_effects(&scene, &camera, RetroSettings::default(), fixture::fog());
            let d =
                g1.render_with_effects(&scene, &camera, RetroSettings::default(), fixture::fog());
            assert!(image_eq(&c, &d), "GPU cache differs from forced");
            for (name, img) in [
                ("cpu-forced", &a),
                ("cpu-cache", &b),
                ("gpu-forced", &c),
                ("gpu-cache", &d),
            ] {
                img.save_png(Path::new(&arg).join(format!("{name}-{i:02}.png")))
                    .map_err(std::io::Error::other)?;
            }
            let sum: u64 = b
                .pixels
                .iter()
                .zip(&d.pixels)
                .map(|(x, y)| {
                    (0..3)
                        .map(|j| x.color[j].abs_diff(y.color[j]) as u64)
                        .sum::<u64>()
                })
                .sum();
            println!("frame={i:02} cpu={cs:?} gpu={gs:?} cached_vs_forced=identical cpu_gpu_mean={:.4}/255",sum as f64/(384.*288.*3.));
        }
        Ok(())
    }
}
#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    demo::main()
}
