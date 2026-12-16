//! Capturas reproducibles CPU/GPU para una luz en movimiento con cámara fija.
//! cargo run --release --features gpu --example visualizar_luz_cpu_gpu -- <carpeta> [cuadros]
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("Ejecutar con --features gpu");
}

#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use nova3d::gpu_backend::GpuBackend;
    use nova3d::light::Light;
    use nova3d::retro_style::RetroSettings;
    use nova3d::texture::FilterMode;
    use nova3d::SoftwareBackend;
    use std::path::Path;

    let args: Vec<String> = std::env::args().collect();
    let output = args
        .get(1)
        .map(String::as_str)
        .unwrap_or("visualizacion-temporal");
    let frames: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(24);
    if frames < 2 || frames > 240 {
        return Err("usar entre 2 y 240 cuadros".into());
    }
    std::fs::create_dir_all(output)?;
    let (mut scene, camera) = nova3d::showcase::showcase_scene(4.0 / 3.0);
    for object in &mut scene.objects {
        object.material.filter = FilterMode::Nearest;
    }
    let cpu = SoftwareBackend::new(320, 240);
    let gpu = GpuBackend::new(320, 240).map_err(std::io::Error::other)?;
    let cfg = RetroSettings::classic(); // 5 bits + dithering, NO snapping.
    println!(
        "adaptador: {} | camera=estática, snapping=0, niebla=off, cuadros={frames}",
        gpu.adapter_info
    );
    for i in 0..frames {
        let t = (i as f32) * std::f32::consts::TAU / (frames as f32);
        if let Some(Light::Point { position, .. }) = scene.lights.get_mut(2) {
            position.x = -2.5 + 3.0 * t.sin();
        } else {
            return Err("La escena showcase no tiene la luz esperada".into());
        }
        let a = cpu.render_scene_with_retro(&scene, &camera, cfg);
        let b = gpu.render_with_retro(&scene, &camera, cfg);
        for (label, frame) in [("cpu", &a), ("gpu", &b)] {
            frame
                .save_png(Path::new(output).join(format!("{label}-{i:03}.png")))
                .map_err(std::io::Error::other)?;
        }
        let sum: u64 = a
            .pixels
            .iter()
            .zip(&b.pixels)
            .map(|(x, y)| {
                (0..3)
                    .map(|c| (i32::from(x.color[c]) - i32::from(y.color[c])).unsigned_abs() as u64)
                    .sum::<u64>()
            })
            .sum();
        println!(
            "frame={i:02} light_x={:.3} mean_rgb_diff={:.4}/255",
            -2.5 + 3.0 * t.sin(),
            sum as f64 / (320.0 * 240.0 * 3.0)
        );
    }
    Ok(())
}
