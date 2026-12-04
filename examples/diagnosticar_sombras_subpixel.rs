//! Moving shadow caster/light: separate native CPU and GPU depth maps and on/off renders.
#[cfg(feature = "gpu")]
mod shadow_shared;
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("requires --features gpu");
}
#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use nova3d::{
        fog::FogSettings, gpu_backend::GpuBackend, math::Vec3, retro_style::RetroSettings,
        SoftwareBackend, Transform,
    };
    use std::{fmt::Write, io::Write as _, path::PathBuf};
    let root = PathBuf::from(std::env::args().nth(1).ok_or("output directory required")?);
    std::fs::create_dir_all(&root)?;
    let (w, h) = (192, 144);
    let gpu = GpuBackend::new(w, h).map_err(std::io::Error::other)?;
    println!(
        "adapter={} screen={}x{} maps=128,256 PCF=1,3 camera=fixed",
        gpu.adapter_info, w, h
    );
    let mut csv=String::from("motion,map,pcf,frame,cpu_map_covered,gpu_map_covered,map_coverage_diff,map_common_gt1e5,map_common_max_depth,cpu_effect_gt5,gpu_effect_gt5,effect_delta_mean,effect_delta_over16,gpu_on_hash,gpu_off_hash\n");
    for motion in ["light", "caster"] {
        for size in [128, 256] {
            for pcf in [1, 3] {
                for frame in 0..12 {
                    let t = -1.1 + 2.2 * frame as f32 / 11.;
                    let (mut scene, cam) = shadow_shared::scene();
                    if motion == "caster" {
                        scene.objects[1].transform = Transform::at(Vec3::new(t * 1.1, 1.25, 0.))
                            .with_scale(Vec3::new(1.8, 2.5, 1.8))
                            .to_matrix();
                    }
                    let lc = shadow_shared::light_camera(
                        &mut scene,
                        if motion == "light" { t } else { 0. },
                    );
                    let map = shadow_shared::cpu_shadow(&scene, &lc, size);
                    let mut cpu = SoftwareBackend::new(w, h);
                    shadow_shared::configure_cpu(&mut cpu, map.clone(), &lc, size);
                    cpu.shadow_pcf = pcf;
                    gpu.render_shadow_map_on_gpu(
                        &scene,
                        lc.view_projection(),
                        size,
                        size,
                        shadow_shared::BIAS,
                        pcf,
                        shadow_shared::DARKNESS,
                    );
                    let gm = gpu
                        .read_current_shadow_map()
                        .ok_or("GPU shadow map unavailable")?;
                    assert_eq!(gm.len(), map.len());
                    assert!(map.iter().all(|d| d.is_finite() && *d >= 0. && *d <= 1.));
                    assert!(gm.iter().all(|d| d.is_finite() && *d >= 0. && *d <= 1.));
                    let on_cpu = cpu.render_scene_with_effects(
                        &scene,
                        &cam,
                        RetroSettings::default(),
                        FogSettings::default(),
                    );
                    let on_gpu = gpu
                        .render_effects_with_depth(
                            &scene,
                            &cam,
                            RetroSettings::default(),
                            FogSettings::default(),
                        )
                        .map_err(std::io::Error::other)?;
                    cpu.shadow_map = None;
                    gpu.clear_shadows();
                    let off_cpu = cpu.render_scene_with_effects(
                        &scene,
                        &cam,
                        RetroSettings::default(),
                        FogSettings::default(),
                    );
                    let off_gpu = gpu
                        .render_effects_with_depth(
                            &scene,
                            &cam,
                            RetroSettings::default(),
                            FogSettings::default(),
                        )
                        .map_err(std::io::Error::other)?;
                    let (mut nc, mut ng, mut mismatch, mut over, mut md) =
                        (0usize, 0usize, 0usize, 0usize, 0f32);
                    for (a, b) in map.iter().zip(&gm) {
                        let (c, g) = (*a < 1., *b < 1.);
                        nc += usize::from(c);
                        ng += usize::from(g);
                        mismatch += usize::from(c != g);
                        if c && g {
                            let d = (a - b).abs();
                            md = md.max(d);
                            over += usize::from(d > 1e-5);
                        }
                    }
                    let (mut sc, mut sg, mut sd, mut high) = (0usize, 0usize, 0u64, 0usize);
                    for i in 0..on_cpu.pixels.len() {
                        let mut dc = 0;
                        let mut dg = 0;
                        let mut dh = 0;
                        for k in 0..3 {
                            let ca = i16::from(off_cpu.pixels[i].color[k])
                                - i16::from(on_cpu.pixels[i].color[k]);
                            let ga = i16::from(off_gpu.pixels[i].color[k])
                                - i16::from(on_gpu.pixels[i].color[k]);
                            dc = dc.max(ca.abs());
                            dg = dg.max(ga.abs());
                            let d = (ca - ga).unsigned_abs();
                            dh = dh.max(d);
                            sd += u64::from(d);
                        }
                        sc += usize::from(dc > 5);
                        sg += usize::from(dg > 5);
                        high += usize::from(dh > 16);
                    }
                    let label = format!("{motion}-{size}-pcf{pcf}-{frame:02}");
                    for (name, fb) in [
                        ("cpu-on", &on_cpu),
                        ("gpu-on", &on_gpu),
                        ("cpu-off", &off_cpu),
                        ("gpu-off", &off_gpu),
                    ] {
                        fb.save_png(root.join(format!("{label}-{name}.png")))
                            .map_err(std::io::Error::other)?;
                    }
                    for (name, values) in [("cpu-map", &map), ("gpu-map", &gm)] {
                        let mut f =
                            std::fs::File::create(root.join(format!("{label}-{name}.f32le")))?;
                        for v in values {
                            f.write_all(&v.to_le_bytes())?;
                        }
                    }
                    writeln!(csv,"{motion},{size},{pcf},{frame},{nc},{ng},{mismatch},{over},{md:.9},{sc},{sg},{:.6},{high},{},{}",sd as f64/(w*h*3) as f64,on_gpu.hash(),off_gpu.hash())?;
                }
            }
        }
    }
    std::fs::write(root.join("resultados.csv"), csv)?;
    Ok(())
}
