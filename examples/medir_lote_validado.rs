//! Compare GPU static-batch choices in a reproducible offscreen scene.
//! cargo run --release --features gpu --example medir_lote_validado -- MODE EXTRA FRAMES OUT.png
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("requires --features gpu");
}
#[cfg(feature = "gpu")]
#[path = "materiales_shared/mod.rs"]
mod fixture;
#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use nova3d::gpu_backend::GpuBackend;
    use nova3d::math::Vec3;
    use nova3d::texture::FilterMode;
    use nova3d::{Backend, Transform};
    use std::time::Instant;
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() != 4 {
        return Err("usage: direct|frozen|checked EXTRA FRAMES OUT.png".into());
    }
    let mode = &args[0];
    if !["direct", "frozen", "checked"].contains(&mode.as_str()) {
        return Err("bad mode".into());
    }
    let extra: usize = args[1].parse()?;
    let frames: usize = args[2].parse()?;
    if extra > 1024 || !(16..=10000).contains(&frames) {
        return Err("invalid extras/frames".into());
    }
    let (mut s, c) = fixture::scene(FilterMode::Bilinear);
    let template = s.objects[11].clone();
    for i in 0..extra {
        let mut obj = template.clone();
        obj.transform = Transform::at(Vec3::new(
            -3. + (i % 8) as f32 * 0.85,
            0.3,
            2. - (i / 8) as f32 * 0.7,
        ))
        .with_scale(Vec3::new(0.4, 0.6, 0.4))
        .to_matrix();
        s.objects.push(obj);
    }
    let mut dynamic = template.clone();
    dynamic.transform = Transform::at(Vec3::new(1.7, 0.5, 0.3))
        .with_scale(Vec3::new(1., 1., 1.))
        .to_matrix();
    s.objects.push(dynamic);
    let n = s.objects.len() - 1;
    let gpu = GpuBackend::new(384, 288).map_err(std::io::Error::other)?;
    if mode == "checked" {
        gpu.set_validated_static_scene(&s, n);
    }
    if mode == "frozen" {
        gpu.set_static_scene(&s, n);
    }
    let render = |s: &mut nova3d::Scene, i: usize| {
        s.objects[n].transform.m[3] = 1.7 + 0.15 * (i % 8) as f32;
        gpu.render_scene(s, &c)
    };
    for i in 0..8 {
        std::hint::black_box(render(&mut s, i));
    }
    let mut times = Vec::with_capacity(frames);
    for i in 0..frames {
        let start = Instant::now();
        std::hint::black_box(render(&mut s, i));
        times.push(start.elapsed().as_secs_f64() * 1000.);
    }
    // Capture a common final position, independently of sample count.
    let img = render(&mut s, 0);
    img.save_png(&args[3]).map_err(std::io::Error::other)?;
    times.sort_by(f64::total_cmp);
    let rss = std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|s| s.starts_with("VmRSS:"))?
                .split_whitespace()
                .nth(1)?
                .parse::<u64>()
                .ok()
        });
    println!("adapter={} mode={} resolution=384x288 objects={} static={} dynamic=1 readback=true shadows=false fog=false warmup=8 frames={} median_ms={:.6} p90_ms={:.6} static_builds={} rss_kib={:?}",gpu.adapter_info,mode,s.objects.len(),n,frames,(times[(frames-1)/2]+times[frames/2])/2.,times[(frames*9/10).min(frames-1)],gpu.static_batch_build_count(),rss);
    Ok(())
}
