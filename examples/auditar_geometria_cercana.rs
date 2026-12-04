//! Pair CPU/GPU visible-surface, order and coverage using real joint GPU depth.
#[cfg(feature = "gpu")]
mod geometria_cercana_shared;
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("requires --features gpu");
}
#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use geometria_cercana_shared::*;
    use nova3d::{
        fog::FogSettings, gpu_backend::GpuBackend, retro_style::RetroSettings, Framebuffer,
        SoftwareBackend,
    };
    use std::fmt::Write;
    let dir = std::path::PathBuf::from(std::env::args().nth(1).ok_or("output directory")?);
    std::fs::create_dir_all(&dir)?;
    let cpu = SoftwareBackend::new(W, H);
    let gpu = GpuBackend::new(W, H).map_err(std::io::Error::other)?;
    println!("adapter={} camera=fixed size={}x{}", gpu.adapter_info, W, H);
    let mut csv=String::from("projection,slope,separation,frame,shared,cpu_wrong_ab,cpu_wrong_ba,gpu_wrong_ab,gpu_wrong_ba,cpu_order,gpu_order,mask_diff_single,mask_diff_combined,color_diff_ab_gt24,cpu_hash_ab,gpu_hash_a,gpu_hash_b,gpu_hash_ab,gpu_hash_ba\n");
    let hash = |f: &Framebuffer| {
        let mut v = 14695981039346656037u64;
        for p in &f.pixels {
            for b in p.depth.to_bits().to_le_bytes().into_iter().chain(p.color) {
                v = (v ^ u64::from(b)).wrapping_mul(1099511628211);
            }
        }
        v
    };
    for ortho in [false, true] {
        for slope in 0..3 {
            for (sepname, sep) in [
                ("m0p01", -0.01f32),
                ("m0p001", -0.001),
                ("m0p0001", -0.0001),
                ("m0p00001", -0.00001),
                ("m0p000001", -0.000001),
                ("tie", 0.),
                ("p0p000001", 0.000001),
                ("p0p00001", 0.00001),
                ("p0p0001", 0.0001),
                ("p0p001", 0.001),
                ("p0p01", 0.01),
            ] {
                for frame in 0..8 {
                    let (mut s, cam) = scene(slope, frame, sep, ortho);
                    let red = s.objects[0].clone();
                    let blue = s.objects[1].clone();
                    let scenarios = [
                        vec![red.clone()],
                        vec![blue.clone()],
                        vec![red.clone(), blue.clone()],
                        vec![blue, red],
                    ];
                    let mut cc = Vec::new();
                    let mut gg = Vec::new();
                    for objs in scenarios {
                        s.objects = objs;
                        cc.push(cpu.render_scene_with_effects(
                            &s,
                            &cam,
                            RetroSettings::default(),
                            FogSettings::default(),
                        ));
                        gg.push(
                            gpu.render_effects_with_depth(
                                &s,
                                &cam,
                                RetroSettings::default(),
                                FogSettings::default(),
                            )
                            .map_err(std::io::Error::other)?,
                        );
                    }
                    let mut shared = 0usize;
                    let mut wrong = [0usize; 4];
                    let mut co = 0usize;
                    let mut go = 0usize;
                    let mut single = 0usize;
                    let mut combined = 0usize;
                    let mut color = 0usize;
                    for i in 0..(W * H) as usize {
                        let mask = |f: &Framebuffer| f.pixels[i].depth < 1.;
                        let shared_here =
                            mask(&cc[0]) && mask(&cc[1]) && mask(&gg[0]) && mask(&gg[1]);
                        if shared_here {
                            shared += 1;
                            if sep != 0. {
                                let blue = sep > 0.;
                                for (j, p) in [&cc[2], &cc[3], &gg[2], &gg[3]].iter().enumerate() {
                                    let c = p.pixels[i].color;
                                    let is_blue = c[2] > 200 && c[0] < 20;
                                    let is_red = c[0] > 200 && c[2] < 20;
                                    if !(if blue { is_blue } else { is_red }) {
                                        wrong[j] += 1;
                                    }
                                }
                            }
                        }
                        co += usize::from(cc[2].pixels[i].color != cc[3].pixels[i].color);
                        go += usize::from(gg[2].pixels[i].color != gg[3].pixels[i].color);
                        single += usize::from(mask(&cc[0]) != mask(&gg[0]))
                            + usize::from(mask(&cc[1]) != mask(&gg[1]));
                        combined += usize::from(mask(&cc[2]) != mask(&gg[2]));
                        color += usize::from((0..3).any(|k| {
                            cc[2].pixels[i].color[k].abs_diff(gg[2].pixels[i].color[k]) > 24
                        }));
                    }
                    if shared < 300 {
                        return Err(format!(
                            "insufficient common overlap {shared} at {slope}/{sepname}/{frame}"
                        )
                        .into());
                    }
                    let proj = if ortho { "ortho" } else { "persp" };
                    writeln!(csv,"{proj},{slope},{sepname},{frame},{shared},{},{},{},{},{co},{go},{single},{combined},{color},{},{},{},{},{}",wrong[0],wrong[1],wrong[2],wrong[3],cc[2].hash(),hash(&gg[0]),hash(&gg[1]),hash(&gg[2]),hash(&gg[3]))?;
                    let label = format!("{proj}-s{slope}-{sepname}-{frame:02}");
                    for (n, f) in [
                        ("cpu-ab", &cc[2]),
                        ("cpu-ba", &cc[3]),
                        ("gpu-ab", &gg[2]),
                        ("gpu-ba", &gg[3]),
                    ] {
                        f.save_png(dir.join(format!("{label}-{n}.png")))?;
                    }
                }
            }
        }
    }
    std::fs::write(dir.join("resultados.csv"), csv)?;
    Ok(())
}
