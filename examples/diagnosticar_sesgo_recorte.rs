//! Fixed-camera near/far clipping and fog with optional material depth bias.
//! cargo run --release --features gpu --example diagnosticar_sesgo_recorte -- OUT
#[cfg(feature = "gpu")]
#[path = "sesgo_recorte_shared/mod.rs"]
mod fixture;
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("requires gpu feature");
}
#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use fixture::{BIASES, FRAMES, H, W};
    use nova3d::{gpu_backend::GpuBackend, retro_style::RetroSettings, SoftwareBackend};
    use std::{fmt::Write, path::PathBuf};
    let out = PathBuf::from(std::env::args().nth(1).ok_or("OUT required")?);
    std::fs::create_dir_all(&out)?;
    let cpu = SoftwareBackend::new(W, H);
    let gpu = GpuBackend::new(W, H).map_err(std::io::Error::other)?;
    println!(
        "adapter={} fixed_camera resolution={W}x{H} frames={FRAMES}",
        gpu.adapter_info
    );
    let mut csv=String::from("projection,plane,bias,fog,frame,cpu_visible,gpu_visible,coverage_mismatch,common_visible,mean_rgb_full,mean_rgb_common,pixels_over24\n");
    for ortho in [false, true] {
        for far in [false, true] {
            for (bi, bias) in BIASES.into_iter().enumerate() {
                for fog in [false, true] {
                    for frame in 0..FRAMES {
                        let (scene, cam) = fixture::scene(ortho, far, frame, bias);
                        let fog_setting = fixture::fog(fog);
                        let a = cpu.render_scene_with_effects(
                            &scene,
                            &cam,
                            RetroSettings::default(),
                            fog_setting,
                        );
                        let b = gpu.render_with_effects(
                            &scene,
                            &cam,
                            RetroSettings::default(),
                            fog_setting,
                        );
                        let (
                            mut ac,
                            mut bc,
                            mut mismatch,
                            mut both,
                            mut sum,
                            mut common_sum,
                            mut high,
                        ) = (0usize, 0usize, 0usize, 0usize, 0u64, 0u64, 0usize);
                        for (p, q) in a.pixels.iter().zip(&b.pixels) {
                            let ca = p.color[0] != 0 || p.color[1] != 0 || p.color[2] != 0;
                            let cb = q.color[0] != 0 || q.color[1] != 0 || q.color[2] != 0;
                            ac += usize::from(ca);
                            bc += usize::from(cb);
                            mismatch += usize::from(ca != cb);
                            both += usize::from(ca && cb);
                            let d = [
                                p.color[0].abs_diff(q.color[0]),
                                p.color[1].abs_diff(q.color[1]),
                                p.color[2].abs_diff(q.color[2]),
                            ];
                            let s = d.iter().map(|&n| u64::from(n)).sum::<u64>();
                            sum += s;
                            if ca && cb {
                                common_sum += s;
                            }
                            high += usize::from(*d.iter().max().unwrap() > 24);
                        }
                        let proj = if ortho { "ortho" } else { "perspectiva" };
                        let plane = if far { "lejano" } else { "cercano" };
                        let full = sum as f64 / (W * H * 3) as f64;
                        let common = if both == 0 {
                            0.
                        } else {
                            common_sum as f64 / (both * 3) as f64
                        };
                        writeln!(csv,"{proj},{plane},{bias},{fog},{frame},{ac},{bc},{mismatch},{both},{full:.6},{common:.6},{high}")?;
                        if fog {
                            a.save_png(
                                out.join(format!("{proj}-{plane}-b{bi}-cpu-{frame:03}.png")),
                            )?;
                            b.save_png(
                                out.join(format!("{proj}-{plane}-b{bi}-gpu-{frame:03}.png")),
                            )?;
                        }
                    }
                }
            }
        }
    }
    std::fs::write(out.join("resultados.csv"), csv)?;
    Ok(())
}
