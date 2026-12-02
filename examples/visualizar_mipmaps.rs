//! Reproducible comparison and benchmark, Vulkan software or physical adapter.
#[cfg(feature = "gpu")]
mod materiales_shared;
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("use --features gpu");
}
#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use nova3d::gpu_backend::GpuBackend;
    use nova3d::retro_style::RetroSettings;
    use nova3d::texture::{FilterMode, TextureSettings};
    use nova3d::{Color, SoftwareBackend, Texture};
    use std::{path::Path, time::Instant};
    let args: Vec<_> = std::env::args().collect();
    let bench = args.get(1).is_some_and(|s| s == "bench");
    let dir = args
        .get(1)
        .map(String::as_str)
        .unwrap_or("mipmaps-temporal");
    if !bench {
        std::fs::create_dir_all(dir)?;
    }
    let (w, h) = (384, 288);
    let (mut s, mut camera) = materiales_shared::scene(FilterMode::Nearest);
    // A deliberately high-frequency test floor reveals aliasing and temporal instability.
    s.objects[0].material.diffuse_texture = Some(Texture::checker(
        128,
        128,
        Color::rgb(0.65, 0.62, 0.53),
        Color::rgb(0.16, 0.17, 0.15),
    ));
    let lc = materiales_shared::light_camera(&mut s, 0.);
    let mut cpu = SoftwareBackend::new(w, h);
    let gpu = GpuBackend::new(w, h).map_err(std::io::Error::other)?;
    materiales_shared::configure_cpu(&mut cpu, materiales_shared::cpu_map(&s, &lc), &lc);
    gpu.render_shadow_map_on_gpu(
        &s,
        lc.view_projection(),
        materiales_shared::MAP,
        materiales_shared::MAP,
        materiales_shared::BIAS,
        materiales_shared::PCF,
        materiales_shared::DARKNESS,
    );
    let retro = RetroSettings::classic();
    let fog = materiales_shared::fog();
    println!("adapter={} res={w}x{h} floor=checker128 fog=on shadow=256 PCF=3 retro=classic static_light maps_precomputed",gpu.adapter_info);
    if bench {
        for filter in [FilterMode::Nearest, FilterMode::Bilinear] {
            for o in &mut s.objects {
                o.material.filter = filter;
            }
            for on in [false, true] {
                gpu.set_texture_settings(TextureSettings { mipmaps: on });
                for backend in ["CPU", "GPU"] {
                    let run = || {
                        if backend == "CPU" {
                            std::hint::black_box(cpu.render_scene_with_texture_settings(
                                &s,
                                &camera,
                                retro,
                                fog,
                                TextureSettings { mipmaps: on },
                            ));
                        } else {
                            std::hint::black_box(gpu.render_with_effects(&s, &camera, retro, fog));
                        }
                    };
                    for _ in 0..3 {
                        run();
                    }
                    let mut times = Vec::new();
                    for _ in 0..20 {
                        let t = Instant::now();
                        run();
                        times.push(t.elapsed().as_secs_f64() * 1000.);
                    }
                    times.sort_by(|a, b| a.total_cmp(b));
                    println!(
                        "{backend} filter={filter:?} mipmaps={on} median_ms={:.3} p90_ms={:.3}",
                        times[10], times[18]
                    );
                }
            }
        }
        return Ok(());
    }
    for i in 0..24 {
        let dz = -(i as f32) * 0.0125;
        camera.position.z = 6. + dz;
        camera.target.z = -8. + dz;
        for on in [false, true] {
            gpu.set_texture_settings(TextureSettings { mipmaps: on });
            let a = cpu.render_scene_with_texture_settings(
                &s,
                &camera,
                retro,
                fog,
                TextureSettings { mipmaps: on },
            );
            let b = gpu.render_with_effects(&s, &camera, retro, fog);
            for (name, fb) in [("cpu", &a), ("gpu", &b)] {
                fb.save_png(Path::new(dir).join(format!(
                    "{name}-{}-{i:02}.png",
                    if on { "on" } else { "off" }
                )))
                .map_err(std::io::Error::other)?;
            }
            let sum: u64 = a
                .pixels
                .iter()
                .zip(&b.pixels)
                .map(|(a, b)| {
                    (0..3)
                        .map(|c| a.color[c].abs_diff(b.color[c]) as u64)
                        .sum::<u64>()
                })
                .sum();
            println!(
                "frame={i:02} mipmaps={on} mean={:.4}/255",
                sum as f64 / (w * h * 3) as f64
            );
        }
    }
    Ok(())
}
