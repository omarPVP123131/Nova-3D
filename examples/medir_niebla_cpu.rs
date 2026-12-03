//! Fixed-camera CPU fog benchmark; accepts output directory as the first argument.
#[path = "materiales_shared/mod.rs"]
mod fixture;
use nova3d::{
    retro_style::RetroSettings,
    texture::{FilterMode, TextureQuality},
    SoftwareBackend,
};
use std::{path::Path, time::Instant};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    std::fs::create_dir_all(&out)?;
    println!(
        "camera=fixed no_shadows mipmaps=true aniso=false warmups=4 samples=24 threads={}",
        rayon::current_num_threads()
    );
    let (scene, camera) = fixture::scene(FilterMode::Bilinear);
    let q = TextureQuality {
        mipmaps: true,
        anisotropic_4x: false,
    };
    for (w, h) in [(128, 96), (384, 288), (768, 576)] {
        let r = SoftwareBackend::new(w, h);
        for enabled in [false, true] {
            let fog = if enabled {
                fixture::fog()
            } else {
                Default::default()
            };
            let render = || {
                r.render_scene_with_texture_quality(
                    &scene,
                    &camera,
                    RetroSettings::default(),
                    fog,
                    q,
                )
            };
            for _ in 0..4 {
                std::hint::black_box(render());
            }
            let mut t = Vec::new();
            for _ in 0..24 {
                let now = Instant::now();
                let frame = render();
                t.push(now.elapsed().as_secs_f64() * 1000.);
                std::hint::black_box(frame);
            }
            t.sort_by(f64::total_cmp);
            println!(
                "size={w}x{h} fog={enabled} median_ms={:.6} p90_ms={:.6} samples={t:?}",
                (t[11] + t[12]) * 0.5,
                t[21]
            );
            render()
                .save_png(Path::new(&out).join(format!("fog-{w}-{h}-{enabled}.png")))
                .map_err(std::io::Error::other)?;
        }
    }
    Ok(())
}
