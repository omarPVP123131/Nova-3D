//! Offline rendering of paired 320x240 CPU frames for the retro comparison GIF.
//! cargo run --locked --release -j1 --example retro_animacion -- frames-retro
mod retro_shared;
use nova3d::retro_style::{apply_color_look, RetroLook};
use nova3d::texture::FilterMode;
use nova3d::SoftwareBackend;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "frames-retro".to_owned());
    std::fs::create_dir_all(&output)?;
    let (mut scene, base_camera) = retro_shared::build_scene();
    let renderer = SoftwareBackend {
        cull_backfaces: false,
        ..SoftwareBackend::new(320, 240)
    };
    const FRAMES: usize = 60;
    println!(
        "Rendering {FRAMES} triplets, 320x240, {} triangles",
        scene.triangle_count()
    );
    for i in 0..FRAMES {
        let phase = (i as f32) * std::f32::consts::TAU / FRAMES as f32;
        let mut camera = base_camera.clone();
        // Smooth, periodic camera sway. The exact same camera is used for both.
        camera.position.x += 0.30 * phase.sin();
        camera.position.y += 0.045 * (phase * 2.0).sin();
        camera.target.x += 0.18 * phase.sin();
        for (look, stem, snap) in [
            (RetroLook::Classic, "clasica", 1.0),
            (RetroLook::Clean, "limpia", 0.0),
            (RetroLook::Classic, "clasica-sin-ajuste", 0.0),
        ] {
            for object in &mut scene.objects {
                object.material.filter = if look == RetroLook::Classic {
                    FilterMode::Nearest
                } else {
                    FilterMode::Bilinear
                };
            }
            let mut frame = renderer.render_scene_with_vertex_snap(&scene, &camera, snap);
            retro_shared::fog(&mut frame, &camera);
            apply_color_look(&mut frame, look);
            frame
                .save_png(Path::new(&output).join(format!("{stem}-{i:03}.png")))
                .map_err(std::io::Error::other)?;
        }
    }
    println!("Done. 60 PNG triplets at 12.5 frames per second; no video encoder needed.");
    Ok(())
}
