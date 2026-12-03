//! Fixed-camera, precomputed-map shadow benchmark; no GPU or network required.
#[path = "sombras_multiples_shared/mod.rs"]
mod fixture;
use nova3d::math::Vec3;
use nova3d::{retro_style::RetroSettings, texture::TextureQuality, SoftwareBackend, Transform};
use std::{path::Path, time::Instant};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let out = args.next().unwrap_or_else(|| ".".into());
    let extra: usize = args.next().unwrap_or_else(|| "0".into()).parse()?;
    if extra > 256 {
        return Err("max 256 extra objects".into());
    }
    std::fs::create_dir_all(&out)?;
    let (mut scene, camera) = fixture::scene();
    let template = scene.objects[11].clone();
    for i in 0..extra {
        let mut obj = template.clone();
        let x = -3.0 + ((i % 8) as f32) * 0.85;
        let z = 2.0 - ((i / 8) as f32) * 2.0;
        obj.transform = Transform::at(Vec3::new(x, 0.3, z))
            .with_scale(Vec3::new(0.55, 0.6, 0.55))
            .to_matrix();
        scene.objects.push(obj);
    }
    let maps = fixture::maps(&mut scene, 0.0);
    let cpu = SoftwareBackend::new(384, 288);
    let quality = TextureQuality {
        mipmaps: true,
        anisotropic_4x: false,
    };
    println!("w=384 h=288 camera=fixed extra_objects={extra} objects={} triangles={} threads={} maps=precomputed size=192 fog=off warmup=4 samples=24",scene.objects.len(),scene.triangle_count(),rayon::current_num_threads());
    for (label, num, pcf) in [
        ("none", 0, 3),
        ("two_pcf1", 2, 1),
        ("two_pcf3", 2, 3),
        ("two_pcf5", 2, 5),
        ("one_pcf3", 1, 3),
    ] {
        let mut current = maps[..num].to_vec();
        for m in &mut current {
            m.pcf = pcf;
        }
        let render = || {
            cpu.render_scene_with_light_shadows(
                &scene,
                &camera,
                RetroSettings::default(),
                Default::default(),
                quality,
                &current,
            )
            .unwrap()
        };
        for _ in 0..4 {
            std::hint::black_box(render());
        }
        let mut times = Vec::new();
        for _ in 0..24 {
            let now = Instant::now();
            let frame = render();
            times.push(now.elapsed().as_secs_f64() * 1000.);
            std::hint::black_box(frame);
        }
        times.sort_by(f64::total_cmp);
        println!(
            "case={label} median_ms={:.6} p90_ms={:.6} samples={times:?}",
            (times[11] + times[12]) * 0.5,
            times[21]
        );
        render()
            .save_png(Path::new(&out).join(format!("{label}.png")))
            .map_err(std::io::Error::other)?;
    }
    Ok(())
}
