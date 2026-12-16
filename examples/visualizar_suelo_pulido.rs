//! Fixed / slow straight camera, same scene: mipmapped bilinear vs four-tap.
#[cfg(feature = "gpu")]
mod materiales_shared;
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("use --features gpu");
}
#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use nova3d::retro_style::RetroSettings;
    use nova3d::texture::{FilterMode, TextureQuality};
    use nova3d::{gpu_backend::GpuBackend, SoftwareBackend};
    use std::{path::Path, time::Instant};
    let arg = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "suelo-pulido".to_owned());
    let bench = arg == "bench";
    if !bench {
        std::fs::create_dir_all(&arg)?;
    }
    let (w, h) = (384, 288);
    let (mut scene, mut camera) = materiales_shared::scene(FilterMode::Bilinear);
    let light_camera = materiales_shared::light_camera(&mut scene, 0.);
    let mut cpu = SoftwareBackend::new(w, h);
    materiales_shared::configure_cpu(
        &mut cpu,
        materiales_shared::cpu_map(&scene, &light_camera),
        &light_camera,
    );
    let gpu = GpuBackend::new(w, h).map_err(std::io::Error::other)?;
    gpu.render_shadow_map_on_gpu(
        &scene,
        light_camera.view_projection(),
        materiales_shared::MAP,
        materiales_shared::MAP,
        materiales_shared::BIAS,
        materiales_shared::PCF,
        materiales_shared::DARKNESS,
    );
    // Disable quantization to make surface filtering, not a screen-door Bayer
    // pattern, the subject of the comparison. It remains an independent effect.
    let retro = RetroSettings::default();
    let fog = materiales_shared::fog();
    println!("adapter={} 384x288 floor=procedural tiles64 bilinear mipmaps=on light=static shadow=256 pcf3 fog=on quantization=off",gpu.adapter_info);
    if bench {
        for aniso in [false, true] {
            let q = TextureQuality {
                mipmaps: true,
                anisotropic_4x: aniso,
            };
            gpu.set_texture_quality(q);
            for backend in ["cpu", "gpu"] {
                let run = || {
                    if backend == "cpu" {
                        std::hint::black_box(
                            cpu.render_scene_with_texture_quality(&scene, &camera, retro, fog, q),
                        );
                    } else {
                        std::hint::black_box(gpu.render_with_effects(&scene, &camera, retro, fog));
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
                    "backend={backend} aniso={aniso} median_ms={:.3} p90_ms={:.3}",
                    times[10], times[18]
                );
            }
        }
        return Ok(());
    }
    for i in 0..20 {
        let dz = -(i as f32) * 0.008;
        camera.position.z = 6. + dz;
        camera.target.z = -8. + dz;
        for aniso in [false, true] {
            let q = TextureQuality {
                mipmaps: true,
                anisotropic_4x: aniso,
            };
            gpu.set_texture_quality(q);
            let a = cpu.render_scene_with_texture_quality(&scene, &camera, retro, fog, q);
            let b = gpu.render_with_effects(&scene, &camera, retro, fog);
            for (name, fb) in [("cpu", &a), ("gpu", &b)] {
                fb.save_png(Path::new(&arg).join(format!(
                    "{name}-{}-{i:02}.png",
                    if aniso { "aniso" } else { "normal" }
                )))
                .map_err(std::io::Error::other)?;
            }
            let sum: u64 = a
                .pixels
                .iter()
                .zip(&b.pixels)
                .map(|(x, y)| {
                    (0..3)
                        .map(|c| x.color[c].abs_diff(y.color[c]) as u64)
                        .sum::<u64>()
                })
                .sum();
            println!(
                "frame={i} aniso={aniso} mean={:.4}/255",
                sum as f64 / (w * h * 3) as f64
            );
        }
    }
    Ok(())
}
