//! Near-plane shared-edge and subpixel triangles: measured independently.
#[cfg(feature = "gpu")]
#[path = "recorte_subpixel/mod.rs"]
mod fixtures;
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("requires --features gpu");
}
#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use fixtures::*;
    use nova3d::{
        fog::FogSettings, gpu_backend::GpuBackend, retro_style::RetroSettings, Framebuffer,
        SoftwareBackend,
    };
    use std::fmt::Write;
    let dir = std::path::PathBuf::from(std::env::args().nth(1).ok_or("output dir")?);
    std::fs::create_dir_all(&dir)?;
    let cpu = SoftwareBackend::new(W, H);
    let gpu = GpuBackend::new(W, H).map_err(std::io::Error::other)?;
    let cam = camera();
    println!("adapter={} {}x{}", gpu.adapter_info, W, H);
    let cr = |s: &nova3d::Scene| {
        cpu.render_scene_with_effects(s, &cam, RetroSettings::default(), FogSettings::default())
    };
    let gr = |s: &nova3d::Scene| {
        gpu.render_effects_with_depth(s, &cam, RetroSettings::default(), FogSettings::default())
            .unwrap()
    };
    let mask = |f: &Framebuffer, i: usize| f.pixels[i].depth < 1.;
    let hash = |f: &Framebuffer| {
        let mut z = 14695981039346656037u64;
        for p in &f.pixels {
            for b in p.depth.to_bits().to_le_bytes().into_iter().chain(p.color) {
                z = (z ^ u64::from(b)).wrapping_mul(1099511628211);
            }
        }
        z
    };
    let mut csv=String::from("left,right,offset,diagonal,reverse,safe_samples,cpu_safe_gaps,gpu_safe_gaps,cpu_overlap,gpu_overlap,cpu_gpu_masks,cpu_order_pixels,gpu_order_pixels,gpu_hash_a,gpu_hash_b,gpu_hash_ab,gpu_hash_ba\n");
    for (left, right) in [(0.3, 2.), (2., 0.3), (0.49, 0.51), (0.2, 3.)] {
        for off in [-1. / 256., -1. / 1024., 0., 1. / 1024., 1. / 256.] {
            for diagonal in [false, true] {
                for reverse in [false, true] {
                    let [a, b] = pair(left, right, off, diagonal, reverse);
                    let scenes = [
                        scene(vec![a.clone()]),
                        scene(vec![b.clone()]),
                        scene(vec![a.clone(), b.clone()]),
                        scene(vec![b, a]),
                    ];
                    let cs: Vec<_> = scenes.iter().map(cr).collect();
                    let gs: Vec<_> = scenes.iter().map(gr).collect();
                    let mut n = [0usize; 7];
                    for y in 0..H as usize {
                        for x in 0..W as usize {
                            let i = y * W as usize + x;
                            let c = [mask(&cs[0], i), mask(&cs[1], i)];
                            let g = [mask(&gs[0], i), mask(&gs[1], i)];
                            let inside = safe(x, y, left, right, off);
                            n[0] += usize::from(inside);
                            n[1] += usize::from(inside && !c[0] && !c[1]);
                            n[2] += usize::from(inside && !g[0] && !g[1]);
                            n[3] += usize::from(c[0] && c[1]);
                            n[4] += usize::from(g[0] && g[1]);
                            n[5] += usize::from(c[0] != g[0]) + usize::from(c[1] != g[1]);
                            n[6] += usize::from(cs[2].pixels[i].color != cs[3].pixels[i].color);
                        }
                    }
                    let order = gs[2]
                        .pixels
                        .iter()
                        .zip(&gs[3].pixels)
                        .filter(|(a, b)| a.color != b.color)
                        .count();
                    write!(csv, "{left},{right},{off},{diagonal},{reverse}")?;
                    for v in n {
                        write!(csv, ",{v}")?;
                    }
                    writeln!(
                        csv,
                        ",{order},{},{},{},{}",
                        hash(&gs[0]),
                        hash(&gs[1]),
                        hash(&gs[2]),
                        hash(&gs[3])
                    )?;
                    if left == 0.3 && right == 2. && off == 0. && !diagonal && !reverse {
                        cs[2].save_png(dir.join("near-cpu.png"))?;
                        gs[2].save_png(dir.join("near-gpu.png"))?;
                    }
                }
            }
        }
    }
    std::fs::write(dir.join("near.csv"), csv)?;
    let mut tiny = String::from("size,offset,reverse,cpu_pixels,gpu_pixels,mask_diff,gpu_hash\n");
    for size in [
        0.00025, 0.0005, 0.001, 0.002, 0.004, 0.008, 0.016, 0.03125, 0.0625, 0.125, 0.25, 0.5, 1.,
        2.,
    ] {
        for off in [-1. / 256., -1. / 512., 0., 1. / 512., 1. / 256.] {
            for reverse in [false, true] {
                let s = scene(vec![fixtures::tiny(size, off, reverse)]);
                let c = cr(&s);
                let g = gr(&s);
                let mut n = [0usize; 3];
                for i in 0..c.pixels.len() {
                    let a = mask(&c, i);
                    let b = mask(&g, i);
                    n[0] += usize::from(a);
                    n[1] += usize::from(b);
                    n[2] += usize::from(a != b);
                }
                writeln!(
                    tiny,
                    "{size},{off},{reverse},{},{},{},{}",
                    n[0],
                    n[1],
                    n[2],
                    hash(&g)
                )?;
            }
        }
    }
    std::fs::write(dir.join("tiny.csv"), tiny)?;
    Ok(())
}
