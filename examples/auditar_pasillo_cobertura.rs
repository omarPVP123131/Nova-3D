//! Moving crate in a textured corridor with optional two-light shadows and effects.
#[cfg(feature = "gpu")]
mod sombras_multiples_shared;
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("requires --features gpu");
}
#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use nova3d::{
        fog::FogSettings, gpu_backend::GpuBackend, math::Vec3, retro_style::RetroSettings,
        texture::TextureQuality, Framebuffer, SoftwareBackend, Transform,
    };
    use std::fmt::Write;
    let dir = std::path::PathBuf::from(std::env::args().nth(1).ok_or("output directory")?);
    std::fs::create_dir_all(&dir)?;
    let (w, h) = (320u32, 240u32);
    let cpu = SoftwareBackend::new(w, h);
    let gpu = GpuBackend::new(w, h).map_err(std::io::Error::other)?;
    let q = TextureQuality {
        mipmaps: true,
        anisotropic_4x: false,
    };
    gpu.set_texture_quality(q);
    println!(
        "adapter={} size={w}x{h} fixed-camera shadows=two maps 192x192 pcf3 mipmaps=on",
        gpu.adapter_info
    );
    let hash = |f: &Framebuffer| {
        let mut v = 14695981039346656037u64;
        for p in &f.pixels {
            for b in p.depth.to_bits().to_le_bytes().into_iter().chain(p.color) {
                v = (v ^ u64::from(b)).wrapping_mul(1099511628211);
            }
        }
        v
    };
    let mut csv=String::from("effects,shadows,frame,cpu_gpu_coverage,cpu_gpu_rgb_sum,cpu_gpu_rgb_gt16,gpu_color_depth_hash\n");
    for effects in [false, true] {
        for shadows in [false, true] {
            for frame in 0..8 {
                let (mut scene, cam) = sombras_multiples_shared::scene();
                // Object 11 is the large wooden crate in the reusable corridor fixture.
                assert_eq!(scene.objects.len(), 15);
                scene.objects[11].transform =
                    Transform::at(Vec3::new(-1.95 + 0.7 * frame as f32 / 7., 0.7, 1.))
                        .with_scale(Vec3::new(1.4, 1.4, 1.4))
                        .to_matrix();
                let phase = -0.9 + 1.8 * frame as f32 / 7.;
                let maps = if shadows {
                    sombras_multiples_shared::maps(&mut scene, phase)
                } else {
                    vec![]
                };
                gpu.clear_shadows();
                if shadows {
                    let specs: Vec<_> = maps.iter().map(|m| m.spec()).collect();
                    gpu.render_per_light_shadow_maps_on_gpu(&scene, &specs)
                        .map_err(std::io::Error::other)?;
                }
                let retro = if effects {
                    RetroSettings::classic()
                } else {
                    RetroSettings::default()
                };
                let fog = if effects {
                    sombras_multiples_shared::fog()
                } else {
                    FogSettings::default()
                };
                let a = cpu
                    .render_scene_with_light_shadows(&scene, &cam, retro, fog, q, &maps)
                    .map_err(std::io::Error::other)?;
                let b = gpu
                    .render_effects_with_depth(&scene, &cam, retro, fog)
                    .map_err(std::io::Error::other)?;
                let (mut coverage, mut sum, mut high) = (0usize, 0u64, 0usize);
                for (a, b) in a.pixels.iter().zip(&b.pixels) {
                    coverage += usize::from((a.depth < 1.) != (b.depth < 1.));
                    let ds = [
                        a.color[0].abs_diff(b.color[0]),
                        a.color[1].abs_diff(b.color[1]),
                        a.color[2].abs_diff(b.color[2]),
                    ];
                    sum += ds.iter().map(|&d| u64::from(d)).sum::<u64>();
                    high += usize::from(*ds.iter().max().unwrap() > 16);
                }
                let label = format!("e{}-s{}-{frame:02}", u8::from(effects), u8::from(shadows));
                a.save_png(dir.join(format!("{label}-cpu.png")))?;
                b.save_png(dir.join(format!("{label}-gpu.png")))?;
                writeln!(
                    csv,
                    "{effects},{shadows},{frame},{coverage},{sum},{high},{}",
                    hash(&b)
                )?;
            }
        }
    }
    std::fs::write(dir.join("resultados.csv"), csv)?;
    Ok(())
}
