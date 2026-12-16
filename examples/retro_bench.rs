//! Local microbenchmark, release: includes synchronous GPU readback.
//! cargo run --release --features gpu --example retro_bench
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("Enable --features gpu");
}
#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use nova3d::gpu_backend::GpuBackend;
    use nova3d::retro_style::RetroSettings;
    use nova3d::{Backend, SoftwareBackend};
    let (scene, cam) = nova3d::showcase::showcase_scene(4.0 / 3.0);
    let cpu = SoftwareBackend::new(320, 240);
    let gpu = GpuBackend::new(320, 240).map_err(std::io::Error::other)?;
    println!(
        "adapter: {} | 320x240 | GPU includes synchronous readback",
        gpu.adapter_info
    );
    let clean = RetroSettings::default();
    let classic = RetroSettings::classic();
    for _ in 0..5 {
        std::hint::black_box(cpu.render_scene_with_retro(&scene, &cam, clean));
        std::hint::black_box(cpu.render_scene_with_retro(&scene, &cam, classic));
        std::hint::black_box(gpu.render_scene(&scene, &cam));
        std::hint::black_box(gpu.render_with_retro(&scene, &cam, classic));
    }
    let mut results = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
    for i in 0..20 {
        for n in 0..4 {
            let k = (n + i) % 4;
            let t = std::time::Instant::now();
            match k {
                0 => {
                    std::hint::black_box(cpu.render_scene_with_retro(&scene, &cam, clean));
                }
                1 => {
                    std::hint::black_box(cpu.render_scene_with_retro(&scene, &cam, classic));
                }
                2 => {
                    std::hint::black_box(gpu.render_scene(&scene, &cam));
                }
                _ => {
                    std::hint::black_box(gpu.render_with_retro(&scene, &cam, classic));
                }
            }
            results[k].push(t.elapsed().as_secs_f64() * 1000.0);
        }
    }
    for (name, times) in [
        "cpu-clean",
        "cpu-classic",
        "gpu-clean-readback",
        "gpu-classic-readback",
    ]
    .iter()
    .zip(results.iter_mut())
    {
        times.sort_by(|a, b| a.total_cmp(b));
        println!(
            "{name}: median {:.3} ms/frame, n=20",
            (times[9] + times[10]) / 2.0
        );
    }
    Ok(())
}
