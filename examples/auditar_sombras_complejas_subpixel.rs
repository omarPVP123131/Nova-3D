//! Independently generated per-light CPU/GPU maps, with fog/retro and PCF 5.
#[cfg(feature = "gpu")]
mod sombras_multiples_shared;
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("requires gpu");
}
#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use nova3d::{
        fog::FogSettings, gpu_backend::GpuBackend, retro_style::RetroSettings,
        texture::TextureQuality, SoftwareBackend,
    };
    use std::{fmt::Write, io::Write as _};
    let root = std::path::PathBuf::from(std::env::args().nth(1).ok_or("output directory")?);
    std::fs::create_dir_all(&root)?;
    let (w, h) = (192u32, 144u32);
    let cpu = SoftwareBackend::new(w, h);
    let gpu = GpuBackend::new(w, h).map_err(std::io::Error::other)?;
    let q = TextureQuality {
        mipmaps: true,
        anisotropic_4x: false,
    };
    gpu.set_texture_quality(q);
    println!(
        "adapter={} size={}x{} map=192x192 per-light, mipmaps=on, fixed camera",
        gpu.adapter_info, w, h
    );
    let mut csv=String::from("lights,pcf,fog,retro,frame,map_coverage_diff,map_common_gt1e5,map_common_max,shadow_cpu_pixels,shadow_gpu_pixels,effect_delta_mean,effect_delta_gt16,color_on_mean,color_on_gt16,gpu_on_hash,gpu_off_hash\n");
    for lights in [1usize, 2] {
        for pcf in [1u32, 3, 5] {
            for fog_on in [false, true] {
                for retro_on in [false, true] {
                    for frame in 0..4 {
                        let (mut scene, camera) = sombras_multiples_shared::scene();
                        let phase = -1.2 + 2.4 * frame as f32 / 3.;
                        let mut maps = sombras_multiples_shared::maps(&mut scene, phase);
                        maps.truncate(lights);
                        for m in &mut maps {
                            m.pcf = pcf;
                        }
                        let specs: Vec<_> = maps.iter().map(|m| m.spec()).collect();
                        let fog = if fog_on {
                            sombras_multiples_shared::fog()
                        } else {
                            FogSettings::default()
                        };
                        let retro = if retro_on {
                            RetroSettings::classic()
                        } else {
                            RetroSettings::default()
                        };
                        let label = format!(
                            "l{lights}-p{pcf}-f{}-r{}-{frame:02}",
                            u8::from(fog_on),
                            u8::from(retro_on)
                        );
                        let mut mc = 0usize;
                        let mut mg = 0usize;
                        let mut max = 0f32;
                        for (j, m) in maps.iter().enumerate() {
                            gpu.clear_shadows();
                            gpu.render_shadow_map_on_gpu(
                                &scene, m.light_vp, m.width, m.height, m.bias, m.pcf, m.darkness,
                            );
                            let g = gpu.read_current_shadow_map().ok_or("map readback")?;
                            assert_eq!(g.len(), m.depth.len());
                            assert!(g.iter().all(|x| x.is_finite() && *x >= 0. && *x <= 1.));
                            for (a, b) in m.depth.iter().zip(&g) {
                                let ca = *a < 1.;
                                let cb = *b < 1.;
                                mc += usize::from(ca != cb);
                                if ca && cb {
                                    let d = (a - b).abs();
                                    mg += usize::from(d > 1e-5);
                                    max = max.max(d);
                                }
                            }
                            for (tag, v) in [("cpu", &m.depth), ("gpu", &g)] {
                                let mut out = std::fs::File::create(
                                    root.join(format!("{label}-map{j}-{tag}.f32le")),
                                )?;
                                for x in v {
                                    out.write_all(&x.to_le_bytes())?;
                                }
                            }
                        }
                        gpu.clear_shadows();
                        gpu.render_per_light_shadow_maps_on_gpu(&scene, &specs)
                            .map_err(std::io::Error::other)?;
                        let a = cpu
                            .render_scene_with_light_shadows(&scene, &camera, retro, fog, q, &maps)
                            .map_err(std::io::Error::other)?;
                        let b = gpu
                            .render_effects_with_depth(&scene, &camera, retro, fog)
                            .map_err(std::io::Error::other)?;
                        gpu.clear_shadows();
                        let ao = cpu
                            .render_scene_with_light_shadows(&scene, &camera, retro, fog, q, &[])
                            .map_err(std::io::Error::other)?;
                        let bo = gpu
                            .render_effects_with_depth(&scene, &camera, retro, fog)
                            .map_err(std::io::Error::other)?;
                        let (mut ac, mut bc, mut eff, mut eh, mut colors, mut ch) =
                            (0usize, 0usize, 0u64, 0usize, 0u64, 0usize);
                        for i in 0..a.pixels.len() {
                            let (mut da, mut db, mut de, mut dc) = (0i16, 0i16, 0u16, 0u8);
                            for k in 0..3 {
                                let ca = i16::from(ao.pixels[i].color[k])
                                    - i16::from(a.pixels[i].color[k]);
                                let cb = i16::from(bo.pixels[i].color[k])
                                    - i16::from(b.pixels[i].color[k]);
                                da = da.max(ca.abs());
                                db = db.max(cb.abs());
                                let z = (ca - cb).unsigned_abs();
                                de = de.max(z);
                                eff += u64::from(z);
                                let c = a.pixels[i].color[k].abs_diff(b.pixels[i].color[k]);
                                dc = dc.max(c);
                                colors += u64::from(c);
                            }
                            ac += usize::from(da > 5);
                            bc += usize::from(db > 5);
                            eh += usize::from(de > 16);
                            ch += usize::from(dc > 16);
                        }
                        for (name, fb) in [
                            ("cpu-on", &a),
                            ("gpu-on", &b),
                            ("cpu-off", &ao),
                            ("gpu-off", &bo),
                        ] {
                            fb.save_png(root.join(format!("{label}-{name}.png")))
                                .map_err(std::io::Error::other)?;
                        }
                        writeln!(csv,"{lights},{pcf},{fog_on},{retro_on},{frame},{mc},{mg},{max:.9},{ac},{bc},{:.6},{eh},{:.6},{ch},{},{}",eff as f64/(w*h*3) as f64,colors as f64/(w*h*3) as f64,b.hash(),bo.hash())?;
                    }
                }
            }
        }
    }
    std::fs::write(root.join("resultados.csv"), csv)?;
    Ok(())
}
