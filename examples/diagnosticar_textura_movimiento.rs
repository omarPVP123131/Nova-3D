//! Capture deterministic isolated cases and classify interior/silhouette errors.
//! cargo run --release --features gpu --example diagnosticar_textura_movimiento -- OUT
#[cfg(feature = "gpu")]
#[path = "textura_movimiento_shared/mod.rs"]
mod fixture;
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("Requires gpu feature");
}
#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use fixture::{CASES, FRAMES, H, W};
    use nova3d::gpu_backend::GpuBackend;
    use nova3d::retro_style::RetroSettings;
    use nova3d::texture::{FilterMode, TextureQuality};
    use nova3d::{Color, Material, SoftwareBackend};
    use std::{fmt::Write, path::PathBuf};
    let out = PathBuf::from(std::env::args().nth(1).ok_or("output dir required")?);
    std::fs::create_dir_all(&out)?;
    let cpu = SoftwareBackend::new(W, H);
    let gpu = GpuBackend::new(W, H).map_err(std::io::Error::other)?;
    println!(
        "adapter={} {W}x{H} fixed_camera frames={FRAMES}",
        gpu.adapter_info
    );
    let mut csv=String::from("case,filter,mips,frame,interior_pixels,edge_pixels,coverage_mismatch,interior_mean_rgb,interior_max,interior_over24,edge_mean_rgb,edge_over24,temporal_common_interior,temporal_mean_delta_error\n");
    for case in CASES {
        let texture = fixture::texture(case);
        for filter in [FilterMode::Nearest, FilterMode::Bilinear] {
            for mips in [false, true] {
                let qual = TextureQuality {
                    mipmaps: mips,
                    anisotropic_4x: false,
                };
                gpu.set_texture_quality(qual);
                let label = format!(
                    "{case}-{}-{}",
                    if filter == FilterMode::Nearest {
                        "nearest"
                    } else {
                        "bilinear"
                    },
                    if mips { "mips" } else { "sinmips" }
                );
                let mut previous: Option<(Vec<[u8; 4]>, Vec<[u8; 4]>, Vec<bool>)> = None;
                for frame in 0..FRAMES {
                    let (mut scene, cam) = fixture::scene(case, frame, filter, &texture);
                    let a = cpu.render_scene_with_texture_quality(
                        &scene,
                        &cam,
                        RetroSettings::default(),
                        Default::default(),
                        qual,
                    );
                    let b = gpu.render_with_effects(
                        &scene,
                        &cam,
                        RetroSettings::default(),
                        Default::default(),
                    );
                    scene.objects[0].material = Material::matte(Color::WHITE);
                    let am = cpu.render_scene_with_texture_quality(
                        &scene,
                        &cam,
                        RetroSettings::default(),
                        Default::default(),
                        qual,
                    );
                    let bm = gpu.render_with_effects(
                        &scene,
                        &cam,
                        RetroSettings::default(),
                        Default::default(),
                    );
                    let c: Vec<bool> = am.pixels.iter().map(|p| p.color[0] > 127).collect();
                    let g: Vec<bool> = bm.pixels.iter().map(|p| p.color[0] > 127).collect();
                    let mut interior = vec![false; (W * H) as usize];
                    let (mut inside, mut edge, mut coverage) = (0usize, 0usize, 0usize);
                    for y in 1..H as usize - 1 {
                        for x in 1..W as usize - 1 {
                            let i = y * W as usize + x;
                            interior[i] = (-1..=1).all(|dy| {
                                (-1..=1).all(|dx| {
                                    let k = ((y as isize + dy) * W as isize + (x as isize + dx))
                                        as usize;
                                    c[k] && g[k]
                                })
                            });
                        }
                    }
                    let (mut isum, mut esum, mut imax, mut ihigh, mut ehigh) =
                        (0u64, 0u64, 0u8, 0usize, 0usize);
                    for i in 0..c.len() {
                        coverage += usize::from(c[i] != g[i]);
                        if c[i] || g[i] {
                            let mut max = 0;
                            let mut sum = 0u64;
                            for k in 0..3 {
                                let d = a.pixels[i].color[k].abs_diff(b.pixels[i].color[k]);
                                max = max.max(d);
                                sum += u64::from(d);
                            }
                            if interior[i] {
                                inside += 1;
                                isum += sum;
                                imax = imax.max(max);
                                ihigh += usize::from(max > 24);
                            } else {
                                edge += 1;
                                esum += sum;
                                ehigh += usize::from(max > 24);
                            }
                        }
                    }
                    let mut tn = 0usize;
                    let mut tsum = 0u64;
                    if let Some((pa, pb, pi)) = &previous {
                        for i in 0..c.len() {
                            if interior[i] && pi[i] {
                                tn += 1;
                                for k in 0..3 {
                                    let da = i16::from(a.pixels[i].color[k]) - i16::from(pa[i][k]);
                                    let db = i16::from(b.pixels[i].color[k]) - i16::from(pb[i][k]);
                                    tsum += (da - db).unsigned_abs() as u64;
                                }
                            }
                        }
                    }
                    let mean = |s: u64, n: usize| {
                        if n == 0 {
                            0.0
                        } else {
                            s as f64 / (3 * n) as f64
                        }
                    };
                    writeln!(csv,"{case},{filter:?},{mips},{frame},{inside},{edge},{coverage},{:.6},{imax},{ihigh},{:.6},{ehigh},{tn},{:.6}",mean(isum,inside),mean(esum,edge),mean(tsum,tn))?;
                    assert!(inside > 150, "empty scene: {label} frame {frame}");
                    a.save_png(out.join(format!("{label}-cpu-{frame:03}.png")))?;
                    b.save_png(out.join(format!("{label}-gpu-{frame:03}.png")))?;
                    // Mask/heatmap available for auditing classification, not a replacement for real frames.
                    let mut heat = image::RgbImage::new(W, H);
                    for i in 0..c.len() {
                        let max = (0..3)
                            .map(|k| a.pixels[i].color[k].abs_diff(b.pixels[i].color[k]))
                            .max()
                            .unwrap();
                        let color = if interior[i] {
                            [max, 0, 0]
                        } else if c[i] || g[i] {
                            [0, max, 0]
                        } else {
                            [0, 0, 0]
                        };
                        heat.put_pixel(i as u32 % W, i as u32 / W, image::Rgb(color));
                    }
                    heat.save(out.join(format!("{label}-mapa-{frame:03}.png")))?;
                    previous = Some((
                        a.pixels.iter().map(|p| p.color).collect(),
                        b.pixels.iter().map(|p| p.color).collect(),
                        interior,
                    ));
                }
            }
        }
    }
    std::fs::write(out.join("resultados.csv"), csv)?;
    Ok(())
}
