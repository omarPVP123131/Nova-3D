//! Fixed-camera CPU/GPU shadow demo. `cargo run --features gpu --example visualizar_sombras_cpu_gpu -- OUT`
#[cfg(feature = "gpu")]
mod shadow_shared;
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("use --features gpu");
}
#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use nova3d::gpu_backend::GpuBackend;
    use nova3d::{Backend, SoftwareBackend};
    use std::path::Path;
    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "sombras-temporal".into());
    std::fs::create_dir_all(&dir)?;
    let (w, h) = (320, 240);
    let (mut scene, camera) = shadow_shared::scene();
    let mut cpu = SoftwareBackend::new(w, h);
    let gpu = GpuBackend::new(w, h).map_err(std::io::Error::other)?;
    println!(
        "adaptador={} resolución={w}x{h} mapa={}x{} pcf={} cámara fija luz puntual móvil",
        gpu.adapter_info,
        shadow_shared::MAP,
        shadow_shared::MAP,
        shadow_shared::PCF
    );
    for i in 0..24 {
        let t = std::f32::consts::TAU * (i as f32) / 24.;
        let lc = shadow_shared::light_camera(&mut scene, t);
        let map = shadow_shared::cpu_shadow(&scene, &lc, shadow_shared::MAP);
        shadow_shared::configure_cpu(&mut cpu, map, &lc, shadow_shared::MAP);
        gpu.render_shadow_map_on_gpu(
            &scene,
            lc.view_projection(),
            shadow_shared::MAP,
            shadow_shared::MAP,
            shadow_shared::BIAS,
            shadow_shared::PCF,
            shadow_shared::DARKNESS,
        );
        let a = cpu.render_scene(&scene, &camera);
        let b = gpu.render_scene(&scene, &camera);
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
            "frame={i:02} light=({:.2},{:.2},{:.2}) mean_rgb={:.4}/255",
            lc.position.x,
            lc.position.y,
            lc.position.z,
            sum as f64 / (w * h * 3) as f64
        );
        if i == 0 {
            cpu.shadow_map = None;
            gpu.clear_shadows();
            let c = cpu.render_scene(&scene, &camera);
            let d = gpu.render_scene(&scene, &camera);
            c.save_png(Path::new(&dir).join("cpu-off.png"))
                .map_err(std::io::Error::other)?;
            d.save_png(Path::new(&dir).join("gpu-off.png"))
                .map_err(std::io::Error::other)?;
        }
    }
    Ok(())
}
