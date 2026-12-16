//! `RAYON_NUM_THREADS=2 cargo run --release --features gpu --example medir_sombras`
#[cfg(feature = "gpu")]
mod shadow_shared;
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("use --features gpu");
}
#[cfg(feature = "gpu")]
fn main() {
    use nova3d::gpu_backend::GpuBackend;
    use nova3d::{Backend, SoftwareBackend};
    use std::time::Instant;
    fn measure(mut f: impl FnMut()) {
        for _ in 0..3 {
            f();
        }
        let mut times = Vec::new();
        for _ in 0..30 {
            let t = Instant::now();
            f();
            times.push(t.elapsed().as_secs_f64() * 1000.);
        }
        times.sort_by(|a, b| a.total_cmp(b));
        println!("median_ms={:.3} p90_ms={:.3}", times[15], times[27]);
    }
    let (mut scene, cam) = shadow_shared::scene();
    let lc = shadow_shared::light_camera(&mut scene, 0.7);
    let (w, h) = (320, 240);
    let mut cpu = SoftwareBackend::new(w, h);
    let gpu = GpuBackend::new(w, h).unwrap();
    println!(
        "adapter={} target={w}x{h} shadowmap=256x256 PCF=3 warmup=3 samples=30 gpu_readback=yes",
        gpu.adapter_info
    );
    print!("CPU shadows off ");
    measure(|| {
        std::hint::black_box(cpu.render_scene(&scene, &cam));
    });
    print!("CPU shadows on (includes map) ");
    measure(|| {
        let map = shadow_shared::cpu_shadow(&scene, &lc, 256);
        shadow_shared::configure_cpu(&mut cpu, map, &lc, 256);
        std::hint::black_box(cpu.render_scene(&scene, &cam));
    });
    print!("GPU shadows off ");
    gpu.clear_shadows();
    measure(|| {
        std::hint::black_box(gpu.render_scene(&scene, &cam));
    });
    print!("GPU shadows on (includes map) ");
    measure(|| {
        gpu.render_shadow_map_on_gpu(
            &scene,
            lc.view_projection(),
            256,
            256,
            shadow_shared::BIAS,
            shadow_shared::PCF,
            shadow_shared::DARKNESS,
        );
        std::hint::black_box(gpu.render_scene(&scene, &cam));
    });
}
