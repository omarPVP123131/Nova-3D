//! Additional moving shared-edge cases with x/y shifts and near-plane clipping.
#[cfg(feature = "gpu")]
#[path = "recorte_subpixel/mod.rs"]
mod fixture;
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("requires gpu");
}
#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use fixture::*;
    use nova3d::{
        fog::FogSettings, gpu_backend::GpuBackend, retro_style::RetroSettings, Framebuffer,
        SoftwareBackend,
    };
    use std::fmt::Write;
    let dir = std::path::PathBuf::from(std::env::args().nth(1).ok_or("output")?);
    std::fs::create_dir_all(&dir)?;
    let cpu = SoftwareBackend::new(W, H);
    let gpu = GpuBackend::new(W, H).map_err(std::io::Error::other)?;
    let cam = camera();
    println!("adapter={} camera=fixed {}x{}", gpu.adapter_info, W, H);
    let hash = |f: &Framebuffer| {
        let mut z = 14695981039346656037u64;
        for p in &f.pixels {
            for b in p.depth.to_bits().to_le_bytes().into_iter().chain(p.color) {
                z = (z ^ u64::from(b)).wrapping_mul(1099511628211);
            }
        }
        z
    };
    let mut csv=String::from("geometry,shift,diagonal,reverse,safe_samples,cpu_safe_gaps,gpu_safe_gaps,cpu_overlap,gpu_overlap,cpu_gpu_masks,cpu_order,gpu_order,gpu_hash_a,gpu_hash_b,gpu_hash_ab,gpu_hash_ba\n");
    let shifts = [
        (-1.25, -0.75),
        (-0.125, 0.125),
        (0., 0.),
        (0.125, -0.125),
        (1.25, 0.75),
        (-1. / 256., -1. / 256.),
        (-1. / 256., 0.),
        (-1. / 256., 1. / 256.),
        (0., -1. / 256.),
        (0., 1. / 256.),
        (1. / 256., -1. / 256.),
        (1. / 256., 0.),
        (1. / 256., 1. / 256.),
    ];
    for (kind, left, right) in [("left", 0.3, 2.), ("right", 2., 0.3), ("thin", 0.49, 0.51)] {
        for (phase, (dx, dy)) in shifts.into_iter().enumerate() {
            for diagonal in [false, true] {
                for reverse in [false, true] {
                    let [mut a, mut b] = pair(left, right, dx, diagonal, reverse);
                    for o in [&mut a, &mut b] {
                        for v in &mut o.mesh.vertices {
                            v.position.y -= dy * 2. / H as f32 * (-v.position.z);
                        }
                    }
                    let ss = [
                        scene(vec![a.clone()]),
                        scene(vec![b.clone()]),
                        scene(vec![a.clone(), b.clone()]),
                        scene(vec![b, a]),
                    ];
                    let cc: Vec<_> = ss
                        .iter()
                        .map(|s| {
                            cpu.render_scene_with_effects(
                                s,
                                &cam,
                                RetroSettings::default(),
                                FogSettings::default(),
                            )
                        })
                        .collect();
                    let gg: Vec<_> = ss
                        .iter()
                        .map(|s| {
                            gpu.render_effects_with_depth(
                                s,
                                &cam,
                                RetroSettings::default(),
                                FogSettings::default(),
                            )
                            .unwrap()
                        })
                        .collect();
                    let mut n = [0usize; 8];
                    for y in 0..H as usize {
                        for x in 0..W as usize {
                            let px = x as f32 + 0.5;
                            let py = y as f32 + 0.5;
                            let x0 = 8.5 + dx;
                            let x1 = 88.5 + dx;
                            let t = (px - x0) / (x1 - x0);
                            let inv = (1. - t) / left + t / right;
                            let slope = (1. / right - 1. / left) / (x1 - x0);
                            let safe = px > x0 + 2.
                                && px < x1 - 2.
                                && py > 10.5 + dy
                                && py < 62.5 + dy
                                && inv < 2. - 2. * slope.abs();
                            let i = y * W as usize + x;
                            let mask = |f: &Framebuffer| f.pixels[i].depth < 1.;
                            let cm = [mask(&cc[0]), mask(&cc[1])];
                            let gm = [mask(&gg[0]), mask(&gg[1])];
                            n[0] += usize::from(safe);
                            n[1] += usize::from(safe && !cm[0] && !cm[1]);
                            n[2] += usize::from(safe && !gm[0] && !gm[1]);
                            n[3] += usize::from(cm[0] && cm[1]);
                            n[4] += usize::from(gm[0] && gm[1]);
                            n[5] += usize::from(cm[0] != gm[0]) + usize::from(cm[1] != gm[1]);
                            n[6] += usize::from(cc[2].pixels[i].color != cc[3].pixels[i].color);
                            n[7] += usize::from(gg[2].pixels[i].color != gg[3].pixels[i].color);
                        }
                    }
                    if n[0] < 200 {
                        return Err(format!("vacuous {kind} {phase}").into());
                    }
                    writeln!(
                        csv,
                        "{kind},{phase},{diagonal},{reverse},{},{},{},{},{},{},{},{},{},{},{},{}",
                        n[0],
                        n[1],
                        n[2],
                        n[3],
                        n[4],
                        n[5],
                        n[6],
                        n[7],
                        hash(&gg[0]),
                        hash(&gg[1]),
                        hash(&gg[2]),
                        hash(&gg[3])
                    )?;
                    if phase == 3 && kind == "left" && !diagonal && !reverse {
                        cc[2].save_png(dir.join("adjacent-cpu.png"))?;
                        gg[2].save_png(dir.join("adjacent-gpu.png"))?;
                    }
                }
            }
        }
    }
    std::fs::write(dir.join("resultados.csv"), csv)?;
    Ok(())
}
