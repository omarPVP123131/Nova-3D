//! Fixed-camera object scaling benchmark. CPU culling on/off; optional GPU readback.
//! Example: cargo run --release --features gpu --example medir_escalado -- cpu on visible 64 120 out.png
#[path = "materiales_shared/mod.rs"]
mod fixture;
use nova3d::math::Vec3;
use nova3d::{retro_style::RetroSettings, texture::FilterMode, SoftwareBackend, Transform};
use std::{path::Path, time::Instant};

fn rss_kib() -> Option<u64> {
    // Linux-only observation of current process RSS; absence is not an error.
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    status
        .lines()
        .find(|line| line.starts_with("VmRSS:"))?
        .split_whitespace()
        .nth(1)?
        .parse()
        .ok()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() != 6 {
        return Err("usage: cpu|gpu on|off visible|outside extras frames output.png".into());
    }
    let (backend, cull, placement) = (args[0].as_str(), args[1].as_str(), args[2].as_str());
    if !["cpu", "gpu"].contains(&backend)
        || !["on", "off"].contains(&cull)
        || !["visible", "outside"].contains(&placement)
    {
        return Err("invalid arguments".into());
    }
    let extra: usize = args[3].parse()?;
    let frames: usize = args[4].parse()?;
    if extra > 1024 || !(20..=15000).contains(&frames) {
        return Err("extras max 1024; frames 20..15000".into());
    }
    let (mut scene, camera) = fixture::scene(FilterMode::Bilinear);
    let template = scene.objects[11].clone();
    for i in 0..extra {
        let mut obj = template.clone();
        let x = if placement == "outside" {
            1000.0 + (i % 8) as f32
        } else {
            -3.0 + (i % 8) as f32 * 0.85
        };
        let z = 2.0 - (i / 8) as f32 * 0.7;
        obj.transform = Transform::at(Vec3::new(x, 0.3, z))
            .with_scale(Vec3::new(0.4, 0.6, 0.4))
            .to_matrix();
        scene.objects.push(obj);
    }
    let mut cpu = SoftwareBackend::new(384, 288);
    cpu.cull_frustum = cull == "on";
    #[cfg(feature = "gpu")]
    let gpu = if backend == "gpu" {
        Some(nova3d::gpu_backend::GpuBackend::new(384, 288)?)
    } else {
        None
    };
    #[cfg(not(feature = "gpu"))]
    if backend == "gpu" {
        return Err("compile with --features gpu".into());
    }
    #[cfg(feature = "gpu")]
    if let Some(g) = &gpu {
        println!("adapter={}", g.adapter_info);
    }
    println!("backend={backend} cpu_cull={cull} placement={placement} extra={extra} objects={} triangles={} resolution=384x288 rayon_threads={} shadows=off fog=off texture=bilinear_level0 readback={} warmup=4 frames={frames}", scene.objects.len(), scene.triangle_count(), rayon::current_num_threads(), backend == "gpu");
    let render = || {
        if backend == "cpu" {
            cpu.render_scene_with_retro(&scene, &camera, RetroSettings::default())
        } else {
            #[cfg(feature = "gpu")]
            {
                gpu.as_ref()
                    .unwrap()
                    .render_with_retro(&scene, &camera, RetroSettings::default())
            }
            #[cfg(not(feature = "gpu"))]
            {
                unreachable!()
            }
        }
    };
    for _ in 0..4 {
        std::hint::black_box(render());
    }
    println!("rss_after_warmup_kib={:?}", rss_kib());
    let mut times = Vec::with_capacity(frames);
    let mut last = None;
    for i in 0..frames {
        let start = Instant::now();
        last = Some(render());
        times.push(start.elapsed().as_secs_f64() * 1000.0);
        if (i + 1) % 100 == 0 || i + 1 == frames {
            println!("progress={} rss_kib={:?}", i + 1, rss_kib());
        }
    }
    times.sort_by(f64::total_cmp);
    println!(
        "median_ms={:.6} p90_ms={:.6} min_ms={:.6} max_ms={:.6}",
        (times[(frames - 1) / 2] + times[frames / 2]) / 2.0,
        times[(frames * 9 / 10).min(frames - 1)],
        times[0],
        times[frames - 1]
    );
    last.unwrap()
        .save_png(Path::new(&args[5]))
        .map_err(std::io::Error::other)?;
    Ok(())
}
