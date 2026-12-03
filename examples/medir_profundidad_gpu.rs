//! Exploratory wall-clock overhead of an extra depth render+readback.
//! cargo run --release --features gpu --example medir_profundidad_gpu
#[cfg(feature = "gpu")]
#[path = "shadow_shared/mod.rs"]
mod fixture;
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("requires gpu feature");
}
#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use nova3d::{gpu_backend::GpuBackend, retro_style::RetroSettings, Backend};
    use std::{hint::black_box, time::Instant};
    let (scene, cam) = fixture::scene();
    let gpu = GpuBackend::new(320, 240).map_err(std::io::Error::other)?;
    println!("adapter={} 320x240 objects={} 8 warmups 32 samples 6 alternating pairs; milliseconds wall time",gpu.adapter_info,scene.objects.len());
    for i in 0..8 {
        black_box(gpu.render_scene(&scene, &cam));
        if i % 2 == 0 {
            black_box(
                gpu.render_depth_readback(&scene, &cam, RetroSettings::default())
                    .map_err(std::io::Error::other)?,
            );
        }
    }
    fn measure(
        gpu: &GpuBackend,
        scene: &nova3d::Scene,
        cam: &nova3d::Camera,
        depth: bool,
    ) -> Result<f64, Box<dyn std::error::Error>> {
        let mut v = Vec::new();
        for _ in 0..32 {
            let start = Instant::now();
            black_box(gpu.render_scene(scene, cam));
            if depth {
                black_box(
                    gpu.render_depth_readback(scene, cam, RetroSettings::default())
                        .map_err(std::io::Error::other)?,
                );
            }
            v.push(start.elapsed().as_secs_f64() * 1000.);
        }
        v.sort_by(f64::total_cmp);
        Ok((v[15] + v[16]) * 0.5)
    }
    println!("pair,color_ms,color_plus_depth_ms,difference_ms");
    for i in 0..6 {
        let (a, b) = if i % 2 == 0 {
            (
                measure(&gpu, &scene, &cam, false)?,
                measure(&gpu, &scene, &cam, true)?,
            )
        } else {
            let b = measure(&gpu, &scene, &cam, true)?;
            let a = measure(&gpu, &scene, &cam, false)?;
            (a, b)
        };
        println!("{i},{a:.6},{b:.6},{:.6}", b - a);
    }
    Ok(())
}
