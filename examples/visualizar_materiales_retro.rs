//! Reproducible textured test scene: `cargo run --features gpu --example visualizar_materiales_retro -- OUT`
#[cfg(feature = "gpu")]
mod materiales_shared;
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("use --features gpu");
}
#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use nova3d::gpu_backend::GpuBackend;
    use nova3d::retro_style::RetroSettings;
    use nova3d::texture::FilterMode;
    use nova3d::{Backend, SoftwareBackend};
    use std::path::Path;
    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "materiales-temporal".into());
    std::fs::create_dir_all(&dir)?;
    let (w, h) = (384, 288);
    let (mut scene, camera) = materiales_shared::scene(FilterMode::Nearest);
    let mut cpu = SoftwareBackend::new(w, h);
    let gpu = GpuBackend::new(w, h).map_err(std::io::Error::other)?;
    let retro = RetroSettings::classic();
    let fog = materiales_shared::fog();
    println!("adapter={} res={w}x{h} nearest mipmaps=off fog=on shadow=256 PCF=3 color=5bit+bayer snap=0 camera=fixed",gpu.adapter_info);
    for i in 0..24 {
        let t = std::f32::consts::TAU * (i as f32) / 24.;
        let lc = materiales_shared::light_camera(&mut scene, t);
        let map = materiales_shared::cpu_map(&scene, &lc);
        materiales_shared::configure_cpu(&mut cpu, map, &lc);
        gpu.render_shadow_map_on_gpu(
            &scene,
            lc.view_projection(),
            materiales_shared::MAP,
            materiales_shared::MAP,
            materiales_shared::BIAS,
            materiales_shared::PCF,
            materiales_shared::DARKNESS,
        );
        let a = cpu.render_scene_with_effects(&scene, &camera, retro, fog);
        let b = gpu.render_with_effects(&scene, &camera, retro, fog);
        for (name, fb) in [("cpu", &a), ("gpu", &b)] {
            fb.save_png(Path::new(&dir).join(format!("{name}-{i:02}.png")))
                .map_err(std::io::Error::other)?;
        }
        let sum: u64 = a
            .pixels
            .iter()
            .zip(&b.pixels)
            .map(|(a, b)| {
                (0..3)
                    .map(|c| a.color[c].abs_diff(b.color[c]) as u64)
                    .sum::<u64>()
            })
            .sum();
        println!(
            "frame={i:02} light=({:.2},{:.2},{:.2}) mean={:.4}/255",
            lc.position.x,
            lc.position.y,
            lc.position.z,
            sum as f64 / (w * h * 3) as f64
        );
        if i == 0 {
            let c = cpu.render_scene_with_effects(&scene, &camera, RetroSettings::default(), fog);
            c.save_png(Path::new(&dir).join("cpu-sin-cuantizar.png"))
                .map_err(std::io::Error::other)?;
            let (mut plain, _) = materiales_shared::scene(FilterMode::Nearest);
            materiales_shared::light_camera(&mut plain, t);
            for o in &mut plain.objects {
                o.material.diffuse_texture = None;
            }
            let d = cpu.render_scene_with_effects(&plain, &camera, retro, fog);
            d.save_png(Path::new(&dir).join("cpu-sin-texturas.png"))
                .map_err(std::io::Error::other)?;
        }
    }
    Ok(())
}
