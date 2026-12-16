//! CPU/GPU offscreen latency comparison; GPU includes synchronous readback.
//! cargo run --release --features gpu --example medir_niebla
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("use --features gpu");
}
#[cfg(feature = "gpu")]
fn main() {
    use nova3d::fog::FogSettings;
    use nova3d::gpu_backend::GpuBackend;
    use nova3d::retro_style::RetroSettings;
    use nova3d::{Color, SoftwareBackend};
    use std::time::Instant;
    let (w, h) = (320, 240);
    let (scene, cam) = nova3d::showcase::showcase_scene(w as f32 / h as f32);
    let cpu = SoftwareBackend::new(w, h);
    let gpu = GpuBackend::new(w, h).unwrap();
    let off = FogSettings::default();
    let on = FogSettings {
        enabled: true,
        color: Color::rgb(0.35, 0.41, 0.44),
        start: 3.,
        end: 13.,
        opacity: 0.75,
    };
    println!(
        "adapter={} resolution={w}x{h} samples=30 warmup=3 retro=classic gpu_includes_readback=yes",
        gpu.adapter_info
    );
    for name in ["CPU", "GPU"] {
        for (label, fog) in [("off", off), ("on", on)] {
            let render = || {
                if name == "CPU" {
                    cpu.render_scene_with_effects(&scene, &cam, RetroSettings::classic(), fog)
                } else {
                    gpu.render_with_effects(&scene, &cam, RetroSettings::classic(), fog)
                }
            };
            for _ in 0..3 {
                std::hint::black_box(render());
            }
            let mut times = Vec::new();
            for _ in 0..30 {
                let t = Instant::now();
                std::hint::black_box(render());
                times.push(t.elapsed().as_secs_f64() * 1000.);
            }
            times.sort_by(|a, b| a.total_cmp(b));
            println!(
                "{name} {label}: median={:.3}ms p90={:.3}ms",
                times[15], times[27]
            );
        }
    }
}
