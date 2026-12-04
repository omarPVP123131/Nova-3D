//! Compare color + separate real-depth render vs one combined capture.
#[cfg(feature = "gpu")]
#[path = "shadow_shared/mod.rs"]
mod fixture;
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("requires gpu feature");
}
#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use nova3d::{
        fog::FogSettings, gpu_backend::GpuBackend, math::Vec3, retro_style::RetroSettings,
        Transform,
    };
    use std::{hint::black_box, time::Instant};
    let gpu = GpuBackend::new(384, 288).map_err(std::io::Error::other)?;
    let settings = RetroSettings {
        vertex_snap: 0.,
        color_bits: 5,
        dither: true,
    };
    let fog = FogSettings::default();
    println!(
        "adapter={} resolution=384x288 8 warmups 32 samples 6 pairs alternating order wall_ms",
        gpu.adapter_info
    );
    println!("objects,pair,separate_ms,combined_ms,difference_ms");
    for count in [3, 75] {
        let (mut scene, cam) = fixture::scene();
        if count == 75 {
            let prototype = scene.objects[2].clone();
            for i in 0..72 {
                let mut o = prototype.clone();
                o.transform = Transform::at(Vec3::new(
                    (i % 9) as f32 * 2.0 - 8.0,
                    0.5,
                    (i / 9) as f32 * -2.0 - 2.0,
                ))
                .to_matrix();
                scene.objects.push(o);
            }
        }
        assert_eq!(scene.objects.len(), count);
        let old = gpu.render_with_effects(&scene, &cam, settings, fog);
        let depth = gpu
            .render_depth_readback(&scene, &cam, settings)
            .map_err(std::io::Error::other)?;
        let new = gpu
            .render_effects_with_depth(&scene, &cam, settings, fog)
            .map_err(std::io::Error::other)?;
        assert_eq!(old.hash(), new.hash());
        assert!(depth
            .iter()
            .zip(&new.pixels)
            .all(|(&d, p)| d.to_bits() == p.depth.to_bits()));
        let run = |joint: bool| -> Result<(), Box<dyn std::error::Error>> {
            if joint {
                black_box(
                    gpu.render_effects_with_depth(&scene, &cam, settings, fog)
                        .map_err(std::io::Error::other)?,
                );
            } else {
                black_box(gpu.render_with_effects(&scene, &cam, settings, fog));
                black_box(
                    gpu.render_depth_readback(&scene, &cam, settings)
                        .map_err(std::io::Error::other)?,
                );
            }
            Ok(())
        };
        for _ in 0..8 {
            run(false)?;
            run(true)?;
        }
        let measure = |joint: bool| -> Result<f64, Box<dyn std::error::Error>> {
            let mut samples = Vec::new();
            for _ in 0..32 {
                let now = Instant::now();
                run(joint)?;
                samples.push(now.elapsed().as_secs_f64() * 1000.);
            }
            samples.sort_by(f64::total_cmp);
            Ok((samples[15] + samples[16]) * 0.5)
        };
        for pair in 0..6 {
            let (a, b) = if pair % 2 == 0 {
                (measure(false)?, measure(true)?)
            } else {
                let b = measure(true)?;
                let a = measure(false)?;
                (a, b)
            };
            println!("{count},{pair},{a:.6},{b:.6},{:.6}", b - a);
        }
    }
    Ok(())
}
