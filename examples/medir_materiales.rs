//! Local fixed-scene benchmark. `RAYON_NUM_THREADS=2 cargo run --release --features gpu --example medir_materiales`
#[cfg(feature = "gpu")]
mod materiales_shared;
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("use --features gpu");
}
#[cfg(feature = "gpu")]
fn main() {
    use nova3d::gpu_backend::GpuBackend;
    use nova3d::retro_style::RetroSettings;
    use nova3d::texture::FilterMode;
    use nova3d::SoftwareBackend;
    use std::time::Instant;
    fn measure(mut f: impl FnMut()) {
        for _ in 0..3 {
            f();
        }
        let mut t = Vec::new();
        for _ in 0..20 {
            let start = Instant::now();
            f();
            t.push(start.elapsed().as_secs_f64() * 1000.);
        }
        t.sort_by(|a, b| a.total_cmp(b));
        println!("median_ms={:.3} p90_ms={:.3}", t[10], t[18]);
    }
    let (w, h) = (384, 288);
    let (mut s, c) = materiales_shared::scene(FilterMode::Nearest);
    let lc = materiales_shared::light_camera(&mut s, 0.);
    let mut cpu = SoftwareBackend::new(w, h);
    let gpu = GpuBackend::new(w, h).unwrap();
    materiales_shared::configure_cpu(&mut cpu, materiales_shared::cpu_map(&s, &lc), &lc);
    gpu.render_shadow_map_on_gpu(
        &s,
        lc.view_projection(),
        materiales_shared::MAP,
        materiales_shared::MAP,
        materiales_shared::BIAS,
        materiales_shared::PCF,
        materiales_shared::DARKNESS,
    );
    let retro = RetroSettings::classic();
    let fog = materiales_shared::fog();
    println!("adapter={} resolution={w}x{h} objects={} fog=on shadow=256 pcf=3 retro=classic gpu_readback=yes maps_precomputed=yes samples=20 warmup=3",gpu.adapter_info,s.objects.len());
    for filter in [FilterMode::Nearest, FilterMode::Bilinear] {
        for o in &mut s.objects {
            o.material.filter = filter;
        }
        print!("CPU filter={filter:?} ");
        measure(|| {
            std::hint::black_box(cpu.render_scene_with_effects(&s, &c, retro, fog));
        });
        print!("GPU filter={filter:?} ");
        measure(|| {
            std::hint::black_box(gpu.render_with_effects(&s, &c, retro, fog));
        });
    }
}
