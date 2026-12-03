//! Deterministic fixed-camera CPU texture filtering benchmark, no GPU needed.
#[path = "materiales_shared/mod.rs"]
mod fixture;
use nova3d::texture::{FilterMode, TextureQuality};
use nova3d::{retro_style::RetroSettings, SoftwareBackend};
use std::time::Instant;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    std::fs::create_dir_all(&dir)?;
    let renderer = SoftwareBackend::new(384, 288);
    let options = [
        ("nearest_aniso", FilterMode::Nearest, true),
        ("bilinear", FilterMode::Bilinear, false),
        ("bilinear_aniso", FilterMode::Bilinear, true),
    ];
    println!(
        "384x288 camera=fixed fog=off shadows=off mipmaps=on warmups=4 samples=24 threads={}",
        rayon::current_num_threads()
    );
    for (label, filter, aniso) in options {
        let (scene, camera) = fixture::scene(filter);
        let quality = TextureQuality {
            mipmaps: true,
            anisotropic_4x: aniso,
        };
        let render = || {
            renderer.render_scene_with_texture_quality(
                &scene,
                &camera,
                RetroSettings::default(),
                Default::default(),
                quality,
            )
        };
        for _ in 0..4 {
            std::hint::black_box(render());
        }
        let mut times = Vec::new();
        for _ in 0..24 {
            let start = Instant::now();
            let frame = render();
            let ms = start.elapsed().as_secs_f64() * 1000.;
            std::hint::black_box(frame);
            times.push(ms);
        }
        times.sort_by(f64::total_cmp);
        println!(
            "case={label} median_ms={:.6} p90_ms={:.6} samples={times:?}",
            (times[11] + times[12]) * 0.5,
            times[21]
        );
        render()
            .save_png(std::path::Path::new(&dir).join(format!("{label}.png")))
            .map_err(std::io::Error::other)?;
    }
    Ok(())
}
