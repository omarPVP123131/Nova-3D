//! Timed scene mutations and render stages for CPU and GPU. No presentation.
//! medir_movimiento_multiple cpu|full|suffix EXTRA FRAMES OUT_DIR [capture]
#[path = "sombras_multiples_shared/mod.rs"]
mod fixture;
#[cfg(feature = "gpu")]
use nova3d::gpu_backend::GpuBackend;
use nova3d::light_shadows::{CpuShadowCache, LightShadowSpec};
use nova3d::math::{radians, Vec3};
use nova3d::retro_style::RetroSettings;
use nova3d::texture::TextureQuality;
use nova3d::{Camera, Light, SoftwareBackend, Transform};
use std::{fmt::Write, path::PathBuf, time::Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if !(4..=5).contains(&args.len()) {
        return Err("cpu|full|suffix EXTRA FRAMES OUT_DIR [capture]".into());
    }
    let mode = &args[0];
    let extra: usize = args[1].parse()?;
    let frames: usize = args[2].parse()?;
    if !["cpu", "full", "suffix"].contains(&mode.as_str())
        || !(8..=512).contains(&extra)
        || !(24..=1000).contains(&frames)
    {
        return Err("invalid arguments".into());
    }
    // Diagnostic ablations change the picture and are CPU-only. They measure
    // whole-render alternatives, not additive timings for individual features.
    let ablation = std::env::var("NOVA_CPU_ABLACION").unwrap_or_else(|_| "none".into());
    if !["none", "no_texture", "no_mips", "no_shadow"].contains(&ablation.as_str()) {
        return Err("invalid NOVA_CPU_ABLACION".into());
    }
    if ablation != "none" && mode != "cpu" {
        return Err("NOVA_CPU_ABLACION is CPU-only".into());
    }
    let capture = args.get(4).is_some_and(|a| a == "capture");
    let out = PathBuf::from(&args[3]);
    std::fs::create_dir_all(&out)?;
    let (mut s, camera) = fixture::scene();
    let template = s.objects[11].clone();
    for i in (8..extra).chain(0..8) {
        let mut obj = template.clone();
        obj.transform = Transform::at(Vec3::new(
            -2.8 + (i % 8) as f32 * 0.8,
            0.25,
            1.8 - (i / 8) as f32 * 0.8,
        ))
        .with_scale(Vec3::new(0.38, 0.5, 0.38))
        .to_matrix();
        s.objects.push(obj);
    }
    if ablation == "no_texture" {
        for object in &mut s.objects {
            object.material.diffuse_texture = None;
        }
    }
    let first = 15 + extra - 8;
    let moving = 8;
    // Explicit benchmark-only knob: select the material offset of moving objects.
    // It is not a global engine option. Invalid and non-finite values are rejected.
    let bias: f32 = std::env::var("NOVA_TEST_DEPTH_BIAS")
        .unwrap_or_else(|_| "0".into())
        .parse()?;
    if !bias.is_finite() || !(-0.001..=0.001).contains(&bias) {
        return Err("invalid NOVA_TEST_DEPTH_BIAS".into());
    }
    for object in &mut s.objects[first..first + moving] {
        object.material.depth_bias = bias;
    }
    let base: Vec<f32> = s.objects[first..first + moving]
        .iter()
        .map(|o| o.transform.m[3])
        .collect();
    let cpu = SoftwareBackend::new(384, 288);
    let mut cache = CpuShadowCache::new();
    let quality = TextureQuality {
        mipmaps: ablation != "no_mips",
        anisotropic_4x: false,
    };
    #[cfg(feature = "gpu")]
    let gpu = if mode != "cpu" {
        let g = GpuBackend::new(384, 288).map_err(std::io::Error::other)?;
        g.set_texture_quality(quality);
        if mode == "full" {
            g.set_validated_static_scene(&s, s.objects.len());
        } else {
            g.set_validated_static_scene(&s, s.objects.len() - moving);
        }
        Some(g)
    } else {
        None
    };
    #[cfg(not(feature = "gpu"))]
    if mode != "cpu" {
        return Err("GPU feature required".into());
    }
    #[cfg(feature = "gpu")]
    let adapter = gpu
        .as_ref()
        .map_or("CPU rasterizer", |g| g.adapter_info.as_str());
    #[cfg(not(feature = "gpu"))]
    let adapter = "CPU rasterizer";
    let mut csv = String::new();
    writeln!(csv,"adapter={adapter} mode={mode} resolution=384x288 objects={} moving={} lights=2 moving_lights=2 shadow=two_192_pcf3 fog=on mipmaps={} ablation={} depth_bias={} warmup=8 samples={frames} render_includes_gpu_readback=true",s.objects.len(),moving,quality.mipmaps,ablation,bias)?;
    writeln!(
        csv,
        "frame,shadow_ms,render_ms,maps_rendered,maps_reused,static_builds"
    )?;
    for step in 0..(frames + 8) {
        // The exact same deterministic state sequence in each process.
        let i = if step < 8 { step } else { step - 8 };
        let t = i as f32 * 0.11;
        for j in 0..moving {
            s.objects[first + j].transform.m[3] = base[j] + 0.21 * (t + j as f32 * 0.4).sin();
        }
        if let Light::Point { position, .. } = &mut s.lights[1] {
            position.x = -2.5 + 0.55 * t.sin();
        }
        if let Light::Point { position, .. } = &mut s.lights[2] {
            position.x = 2.5 + 0.45 * (t + 0.8).sin();
        }
        let views: Vec<(LightShadowSpec, Camera)> = [1usize, 2]
            .iter()
            .map(|&idx| {
                let p = match s.lights[idx] {
                    Light::Point { position, .. } => position,
                    _ => unreachable!(),
                };
                let mut c = Camera::new(p, Vec3::new(0., 0.5, 0.), radians(112.), 1.);
                c.near = 0.4;
                c.far = 32.;
                (
                    LightShadowSpec {
                        light_index: idx,
                        width: 192,
                        height: 192,
                        light_vp: c.view_projection(),
                        bias: 0.004,
                        pcf: 3,
                        darkness: 0.9,
                    },
                    c,
                )
            })
            .collect();
        #[cfg(feature = "gpu")]
        let specs: Vec<_> = views.iter().map(|x| x.0).collect();
        let start = Instant::now();
        let stat = if mode == "cpu" {
            cache.update(&s, &views)?
        } else {
            #[cfg(feature = "gpu")]
            {
                gpu.as_ref()
                    .unwrap()
                    .update_per_light_shadow_maps_cached(&s, &specs)?
            }
            #[cfg(not(feature = "gpu"))]
            {
                unreachable!()
            }
        };
        let shadow_ms = start.elapsed().as_secs_f64() * 1000.;
        let start = Instant::now();
        let image = if mode == "cpu" {
            cpu.render_scene_with_light_shadows(
                &s,
                &camera,
                RetroSettings::default(),
                fixture::fog(),
                quality,
                if ablation == "no_shadow" {
                    &[]
                } else {
                    cache.maps()
                },
            )?
        } else {
            #[cfg(feature = "gpu")]
            {
                gpu.as_ref().unwrap().render_with_effects(
                    &s,
                    &camera,
                    RetroSettings::default(),
                    fixture::fog(),
                )
            }
            #[cfg(not(feature = "gpu"))]
            {
                unreachable!()
            }
        };
        let render_ms = start.elapsed().as_secs_f64() * 1000.;
        if step >= 8 {
            #[cfg(feature = "gpu")]
            let builds = gpu.as_ref().map_or(0, |g| g.static_batch_build_count());
            #[cfg(not(feature = "gpu"))]
            let builds = 0;
            writeln!(
                csv,
                "{i},{shadow_ms:.6},{render_ms:.6},{},{},{builds}",
                stat.rendered, stat.reused
            )?;
            if capture || i + 1 == frames {
                image
                    .save_png(out.join(format!("frame-{i:03}.png")))
                    .map_err(std::io::Error::other)?;
            }
        }
    }
    std::fs::write(out.join("resultados.csv"), csv)?;
    Ok(())
}
