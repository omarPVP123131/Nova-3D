//! Real fixed-camera frames for visual inspection of dynamic shadow caching.
//! cargo run --release --features gpu --example visualizar_acciones -- OUTPUT_DIR
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("requires --features gpu");
}
#[cfg(feature = "gpu")]
mod sombras_multiples_shared;
#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use nova3d::gpu_backend::GpuBackend;
    use nova3d::light_shadows::{CpuShadowCache, LightShadowSpec};
    use nova3d::math::radians;
    use nova3d::retro_style::RetroSettings;
    use nova3d::texture::TextureQuality;
    use nova3d::{Camera, Framebuffer, Light, SoftwareBackend};
    use std::fmt::Write as _;
    use std::path::PathBuf;
    let out = PathBuf::from(std::env::args().nth(1).ok_or("missing output directory")?);
    std::fs::create_dir_all(&out)?;
    let (mut scene, camera) = sombras_multiples_shared::scene();
    let cpu = SoftwareBackend::new(384, 288);
    let gpu = GpuBackend::new(384, 288).map_err(std::io::Error::other)?;
    let quality = TextureQuality {
        mipmaps: true,
        anisotropic_4x: false,
    };
    gpu.set_texture_quality(quality);
    let fog = sombras_multiples_shared::fog();
    let retro = RetroSettings::default();
    let object_base = scene.objects[13].transform.m[3];
    let object_base_z = scene.objects[13].transform.m[11];
    let initial_count = scene.objects.len();
    let mut added = scene.objects[11].clone();
    // Visible screen-space overlap without intersecting volumes or coincident
    // front faces: this demonstrates occlusion rather than z-fighting.
    added.transform.m[3] += 1.0;
    added.transform.m[11] -= 1.6;
    let mut log = String::new();
    writeln!(log, "adapter={} resolution=384x288 fog=on shadows=two_192_pcf3 texture=mip_bilinear camera=fixed", gpu.adapter_info)?;
    writeln!(log, "case,frame,phase,object_x,objects,cpu_rendered,cpu_reused,gpu_rendered,gpu_reused,cpu_cache_diff_px,gpu_cache_diff_px,cpu_gpu_mean_rgb,cpu_gpu_max_rgb")?;
    for case in ["luz", "objeto", "insertar"] {
        let mut cache = CpuShadowCache::new();
        gpu.clear_per_light_shadows();
        let mut present = false;
        for i in 0..24 {
            let t = i as f32 / 23.0;
            let phase = if case == "luz" { -1.4 + 2.8 * t } else { 0.0 };
            scene.objects[13].transform.m[3] =
                object_base + if case == "objeto" { 1.2 * t } else { 0.0 };
            // Bring the moving crate closer so its texture can be inspected.
            scene.objects[13].transform.m[11] = if case == "objeto" { 0.3 } else { object_base_z };
            let wanted = case == "insertar" && i >= 12;
            if wanted && !present {
                scene.objects.push(added.clone());
                present = true;
            }
            if !wanted && present {
                scene.objects.pop();
                present = false;
            }
            let specs = sombras_multiples_shared::specs(&mut scene, phase);
            let views: Vec<(LightShadowSpec, Camera)> = specs
                .iter()
                .map(|spec| {
                    let p = match scene.lights[spec.light_index] {
                        Light::Point { position, .. } => position,
                        _ => unreachable!(),
                    };
                    let mut c =
                        Camera::new(p, nova3d::math::Vec3::new(0., 0.5, 0.), radians(112.), 1.);
                    c.near = 0.4;
                    c.far = 32.;
                    (*spec, c)
                })
                .collect();
            let cs = cache.update(&scene, &views)?;
            let a = cpu.render_scene_with_light_shadows(
                &scene,
                &camera,
                retro,
                fog,
                quality,
                cache.maps(),
            )?;
            let gs = gpu.update_per_light_shadow_maps_cached(&scene, &specs)?;
            let b = gpu.render_with_effects(&scene, &camera, retro, fog);
            let forced_maps = sombras_multiples_shared::maps(&mut scene, phase);
            let af = cpu.render_scene_with_light_shadows(
                &scene,
                &camera,
                retro,
                fog,
                quality,
                &forced_maps,
            )?;
            gpu.render_per_light_shadow_maps_on_gpu(&scene, &specs)?;
            let bf = gpu.render_with_effects(&scene, &camera, retro, fog);
            let difference = |a: &Framebuffer, b: &Framebuffer| {
                a.pixels
                    .iter()
                    .zip(&b.pixels)
                    .filter(|(x, y)| x.color[..3] != y.color[..3])
                    .count()
            };
            let cpu_diff = difference(&a, &af);
            let gpu_diff = difference(&b, &bf);
            let mut sum = 0u64;
            let mut max = 0u8;
            for (x, y) in a.pixels.iter().zip(&b.pixels) {
                for k in 0..3 {
                    let d = x.color[k].abs_diff(y.color[k]);
                    sum += u64::from(d);
                    max = max.max(d);
                }
            }
            writeln!(
                log,
                "{case},{i},{phase:.5},{:.5},{},{},{},{},{},{},{},{:.6},{}",
                scene.objects[13].transform.m[3],
                scene.objects.len(),
                cs.rendered,
                cs.reused,
                gs.rendered,
                gs.reused,
                cpu_diff,
                gpu_diff,
                sum as f64 / (384. * 288. * 3.),
                max
            )?;
            if cpu_diff != 0 || gpu_diff != 0 {
                return Err(format!(
                    "cache differs from forced: {case} {i}: CPU={cpu_diff}, GPU={gpu_diff}"
                )
                .into());
            }
            a.save_png(out.join(format!("{case}-cpu-{i:02}.png")))
                .map_err(std::io::Error::other)?;
            b.save_png(out.join(format!("{case}-gpu-{i:02}.png")))
                .map_err(std::io::Error::other)?;
        }
        if present {
            scene.objects.pop();
        }
        assert_eq!(scene.objects.len(), initial_count);
        scene.objects[13].transform.m[3] = object_base;
        scene.objects[13].transform.m[11] = object_base_z;
    }
    std::fs::write(out.join("resultados.csv"), &log)?;
    println!("{log}");
    Ok(())
}
