//! Fixed-camera actual CPU/wgpu captures with opt-in depth offset.
//! cargo run --release --features gpu --example visualizar_sesgo_profundidad -- OUT
#[cfg(feature = "gpu")]
#[path = "sesgo_shared/mod.rs"]
mod fixture;
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("requires gpu feature");
}
#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use nova3d::gpu_backend::GpuBackend;
    use nova3d::{Backend, SoftwareBackend};
    use std::{fmt::Write, path::PathBuf};
    let out = PathBuf::from(std::env::args().nth(1).ok_or("OUT required")?);
    std::fs::create_dir_all(&out)?;
    let cpu = SoftwareBackend::new(320, 240);
    let gpu = GpuBackend::new(320, 240).map_err(std::io::Error::other)?;
    println!(
        "adapter={} camera_fixed=true resolution=320x240",
        gpu.adapter_info
    );
    let mut csv=String::from("bias,frame,cpu_order_changed,gpu_order_changed,cpu_gpu_mean_rgb,cpu_gpu_pixels_over_24,foreground_green\n");
    for (label, bias) in [("sin", 0.), ("con", -0.00003)] {
        for i in 0..24 {
            let (mut scene, camera) = fixture::scene(i, bias, true);
            let a = cpu.render_scene(&scene, &camera);
            let b = gpu.render_scene(&scene, &camera);
            scene.objects.reverse();
            let ar = cpu.render_scene(&scene, &camera);
            let br = gpu.render_scene(&scene, &camera);
            let mut ca = 0usize;
            let mut cg = 0usize;
            let mut total = 0u64;
            let mut high = 0usize;
            let mut green = 0usize;
            for (((p, q), pr), qr) in a
                .pixels
                .iter()
                .zip(&b.pixels)
                .zip(&ar.pixels)
                .zip(&br.pixels)
            {
                ca += usize::from(p.color != pr.color);
                cg += usize::from(q.color != qr.color);
                let ds = [
                    p.color[0].abs_diff(q.color[0]),
                    p.color[1].abs_diff(q.color[1]),
                    p.color[2].abs_diff(q.color[2]),
                ];
                total += ds.iter().map(|&v| u64::from(v)).sum::<u64>();
                high += usize::from(*ds.iter().max().unwrap() > 24);
                green += usize::from(p.color[1] > 200 && p.color[0] < 20 && p.color[2] < 20);
            }
            let mean = total as f64 / (320. * 240. * 3.);
            writeln!(csv, "{label},{i},{ca},{cg},{mean:.6},{high},{green}")?;
            a.save_png(out.join(format!("{label}-cpu-{i:03}.png")))?;
            b.save_png(out.join(format!("{label}-gpu-{i:03}.png")))?;
        }
    }
    std::fs::write(out.join("resultados.csv"), csv)?;
    Ok(())
}
