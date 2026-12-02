//! Two direct lights, each with its own shadow. Camera is fixed.
#[cfg(feature = "gpu")]
mod sombras_multiples_shared;
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("use --features gpu");
}
#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use nova3d::retro_style::RetroSettings;
    use nova3d::texture::TextureQuality;
    use nova3d::{gpu_backend::GpuBackend, SoftwareBackend};
    use std::{path::Path, time::Instant};
    let arg = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "sombras-multiples".into());
    let bench = arg == "bench";
    if !bench {
        std::fs::create_dir_all(&arg)?;
    }
    let (w, h) = (384, 288);
    let (mut scene, camera) = sombras_multiples_shared::scene();
    let cpu = SoftwareBackend::new(w, h);
    let gpu = GpuBackend::new(w, h).map_err(std::io::Error::other)?;
    let q = TextureQuality {
        mipmaps: true,
        anisotropic_4x: false,
    };
    gpu.set_texture_quality(q);
    let retro = RetroSettings::default();
    let fog = sombras_multiples_shared::fog();
    println!("adapter={} {}x{} 2 light maps=192 PCF=3 camera=fixed texture=bilinear+mip fog=on GPU maps independent",gpu.adapter_info,w,h);
    if bench {
        let specs = sombras_multiples_shared::specs(&mut scene, 0.);
        for on in [false, true] {
            for backend in ["cpu", "gpu"] {
                if backend == "gpu" {
                    gpu.clear_shadows();
                }
                let mut run = || {
                    if backend == "cpu" {
                        let maps = if on {
                            sombras_multiples_shared::maps(&mut scene, 0.)
                        } else {
                            vec![]
                        };
                        std::hint::black_box(
                            cpu.render_scene_with_light_shadows(
                                &scene, &camera, retro, fog, q, &maps,
                            )
                            .unwrap(),
                        );
                    } else {
                        if on {
                            gpu.render_per_light_shadow_maps_on_gpu(&scene, &specs)
                                .unwrap();
                        }
                        std::hint::black_box(gpu.render_with_effects(&scene, &camera, retro, fog));
                    }
                };
                for _ in 0..3 {
                    run();
                }
                let mut t = Vec::new();
                for _ in 0..20 {
                    let x = Instant::now();
                    run();
                    t.push(x.elapsed().as_secs_f64() * 1000.);
                }
                t.sort_by(|a, b| a.total_cmp(b));
                println!(
                    "{backend} shadows={on} median_ms={:.3} p90_ms={:.3}",
                    t[10], t[18]
                );
            }
        }
        return Ok(());
    }
    for i in 0..20 {
        let phase = -1.2 + 2.4 * (i as f32) / 19.;
        let maps = sombras_multiples_shared::maps(&mut scene, phase);
        let specs: Vec<_> = maps.iter().map(|m| m.spec()).collect();
        for on in [false, true] {
            let selected = if on { maps.as_slice() } else { &[] };
            let a = cpu
                .render_scene_with_light_shadows(&scene, &camera, retro, fog, q, selected)
                .map_err(std::io::Error::other)?;
            if on {
                gpu.render_per_light_shadow_maps_on_gpu(&scene, &specs)
                    .map_err(std::io::Error::other)?;
            } else {
                gpu.clear_shadows();
            }
            let b = gpu.render_with_effects(&scene, &camera, retro, fog);
            for (name, fb) in [("cpu", &a), ("gpu", &b)] {
                fb.save_png(Path::new(&arg).join(format!(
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
                "frame={i:02} shadows={on} mean={:.4}/255",
                sum as f64 / (w * h * 3) as f64
            );
        }
        if i == 0 {
            for n in 0..2 {
                let f = cpu
                    .render_scene_with_light_shadows(
                        &scene,
                        &camera,
                        retro,
                        fog,
                        q,
                        &maps[n..n + 1],
                    )
                    .unwrap();
                f.save_png(Path::new(&arg).join(format!("cpu-light{}.png", n + 1)))
                    .map_err(std::io::Error::other)?;
            }
        }
    }
    Ok(())
}
