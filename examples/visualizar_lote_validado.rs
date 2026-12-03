//! Compare checked GPU batch, fresh GPU geometry and CPU with fixed camera.
//! cargo run --release --features gpu --example visualizar_lote_validado -- OUTPUT
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("requires --features gpu");
}
#[cfg(feature = "gpu")]
#[path = "sombras_multiples_shared/mod.rs"]
mod fixture;
#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use nova3d::gpu_backend::GpuBackend;
    use nova3d::light_shadows::{CpuShadowCache, LightShadowSpec};
    use nova3d::math::{radians, Vec3};
    use nova3d::retro_style::RetroSettings;
    use nova3d::texture::TextureQuality;
    use nova3d::{Camera, Light};
    use std::{fmt::Write, path::PathBuf};
    let dir = PathBuf::from(std::env::args().nth(1).ok_or("missing output directory")?);
    std::fs::create_dir_all(&dir)?;
    let (mut scene, camera) = fixture::scene();
    scene.objects[13].transform.m[11] = 0.3;
    let (checked, direct) = (GpuBackend::new(384, 288)?, GpuBackend::new(384, 288)?);
    let cpu = nova3d::SoftwareBackend::new(384, 288);
    let quality = TextureQuality {
        mipmaps: true,
        anisotropic_4x: false,
    };
    checked.set_texture_quality(quality);
    direct.set_texture_quality(quality);
    checked.set_validated_static_scene(&scene, 14);
    let mut shadows = CpuShadowCache::new();
    let mut extra = scene.objects[13].clone();
    extra.transform.m[3] = 0.9;
    extra.transform.m[11] = -1.6;
    let mut present = false;
    let mut log = String::new();
    writeln!(
        log,
        "adapter={} resolution=384x288 camera=fixed shadows=two_192_pcf3 fog=on mipmaps=on",
        checked.adapter_info
    )?;
    writeln!(log,"frame,object_x,extra,objects,checked_builds,cached_shadow_rendered,cached_shadow_reused,gpu_checked_vs_fresh_diff_pixels")?;
    for i in 0..24 {
        scene.objects[13].transform.m[3] = 1.8 + 1.2 * i as f32 / 23.;
        let want = (8..16).contains(&i);
        if want && !present {
            scene.objects.push(extra.clone());
            present = true;
        }
        if !want && present {
            scene.objects.pop();
            present = false;
        }
        let specs = fixture::specs(&mut scene, 0.);
        let views: Vec<(LightShadowSpec, Camera)> = specs
            .iter()
            .map(|spec| {
                let p = match scene.lights[spec.light_index] {
                    Light::Point { position, .. } => position,
                    _ => unreachable!(),
                };
                let mut c = Camera::new(p, Vec3::new(0., 0.5, 0.), radians(112.), 1.);
                c.near = 0.4;
                c.far = 32.;
                (*spec, c)
            })
            .collect();
        shadows.update(&scene, &views)?;
        let cs = checked.update_per_light_shadow_maps_cached(&scene, &specs)?;
        direct.render_per_light_shadow_maps_on_gpu(&scene, &specs)?;
        let a = cpu.render_scene_with_light_shadows(
            &scene,
            &camera,
            RetroSettings::default(),
            fixture::fog(),
            quality,
            shadows.maps(),
        )?;
        let b =
            checked.render_with_effects(&scene, &camera, RetroSettings::default(), fixture::fog());
        let c =
            direct.render_with_effects(&scene, &camera, RetroSettings::default(), fixture::fog());
        let dif = b
            .pixels
            .iter()
            .zip(&c.pixels)
            .filter(|(a, b)| a.color[..3] != b.color[..3])
            .count();
        if dif != 0 {
            return Err(format!("GPU checked vs fresh differs at frame {i}: {dif} pixels").into());
        }
        for (name, img) in [("cpu", &a), ("validado", &b), ("sin-lote", &c)] {
            img.save_png(dir.join(format!("{name}-{i:02}.png")))
                .map_err(std::io::Error::other)?;
        }
        writeln!(
            log,
            "{i},{:.4},{present},{},{},{},{},{dif}",
            scene.objects[13].transform.m[3],
            scene.objects.len(),
            checked.static_batch_build_count(),
            cs.rendered,
            cs.reused
        )?;
    }
    std::fs::write(dir.join("resultados.csv"), &log)?;
    println!("{log}");
    Ok(())
}
