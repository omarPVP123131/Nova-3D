//! Shared scene/settings comparison, without fog. Requires a wgpu adapter.
//! cargo run --locked --features gpu --example retro_cpu_gpu -- output-directory
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("Enable --features gpu");
}

#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use nova3d::gpu_backend::GpuBackend;
    use nova3d::retro_style::RetroSettings;
    use nova3d::{texture::FilterMode, SoftwareBackend};
    use std::path::Path;
    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "retro-cpu-gpu".into());
    std::fs::create_dir_all(&dir)?;
    let (mut scene, camera) = nova3d::showcase::showcase_scene(4.0 / 3.0);
    for obj in &mut scene.objects {
        obj.material.filter = FilterMode::Nearest;
    }
    let cpu = SoftwareBackend::new(320, 240);
    let gpu = GpuBackend::new(320, 240).map_err(std::io::Error::other)?;
    eprintln!("GPU adapter: {}", gpu.adapter_info);
    for (name, settings) in [
        ("limpio", RetroSettings::default()),
        ("clasico", RetroSettings::classic()),
        (
            "snap",
            RetroSettings {
                vertex_snap: 1.0,
                ..RetroSettings::classic()
            },
        ),
    ] {
        let a = cpu.render_scene_with_retro(&scene, &camera, settings);
        let b = gpu.render_with_retro(&scene, &camera, settings);
        let mut diff = 0u64;
        for (x, y) in a.pixels.iter().zip(&b.pixels) {
            for c in 0..3 {
                diff += (i32::from(x.color[c]) - i32::from(y.color[c])).unsigned_abs() as u64;
            }
        }
        println!(
            "{name}: mean RGB absolute diff {:.3}/255 (includes edges, textures, lighting)",
            diff as f64 / (320.0 * 240.0 * 3.0)
        );
        a.save_png(Path::new(&dir).join(format!("{name}-cpu.png")))
            .map_err(std::io::Error::other)?;
        b.save_png(Path::new(&dir).join(format!("{name}-gpu.png")))
            .map_err(std::io::Error::other)?;
    }
    Ok(())
}
