//! One scene, two CPU visual treatments, output as PNGs.
//! cargo run --release --example retro_compare -- output-directory
mod retro_shared;
use nova3d::retro_style::{apply_color_look, RetroLook};
use nova3d::texture::FilterMode;
use nova3d::SoftwareBackend;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "retro-output".into());
    std::fs::create_dir_all(&output)?;
    let (mut scene, camera) = retro_shared::build_scene();
    let backend = SoftwareBackend {
        cull_backfaces: false,
        ..SoftwareBackend::new(320, 240)
    };
    for (look, name) in [
        (RetroLook::Classic, "ps1-clasica.png"),
        (RetroLook::Clean, "ps1-limpia.png"),
    ] {
        for obj in &mut scene.objects {
            obj.material.filter = if look == RetroLook::Classic {
                FilterMode::Nearest
            } else {
                FilterMode::Bilinear
            };
        }
        let snap = if look == RetroLook::Classic { 1.0 } else { 0.0 };
        let t = std::time::Instant::now();
        let mut fb = backend.render_scene_with_vertex_snap(&scene, &camera, snap);
        retro_shared::fog(&mut fb, &camera);
        apply_color_look(&mut fb, look);
        let elapsed = t.elapsed().as_secs_f64() * 1000.0;
        let path = Path::new(&output).join(name);
        fb.save_png(&path).map_err(std::io::Error::other)?;
        println!(
            "{}: 320x240, {} triangles, render+fx={elapsed:.2} ms, hash={:016x}",
            path.display(),
            scene.triangle_count(),
            fb.hash()
        );
    }
    Ok(())
}
