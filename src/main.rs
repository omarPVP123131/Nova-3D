//! Nova 3D demo binary.
//!
//! Renders either a built-in showcase scene or an OBJ file you supply, and
//! writes PNG(s) to disk. Run `cargo run --release -- --help` for options.
//!
//! Examples:
//!   cargo run --release
//!   cargo run --release -- --size 1280x720 --out scene.png
//!   cargo run --release -- model.obj --frames 36

use nova3d::math::{radians, Vec3};
use nova3d::obj;
use nova3d::primitives;
use nova3d::texture::Texture;
use nova3d::{Camera, Color, Light, Material, Object, Renderer, Scene, Transform};
use std::time::Instant;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        print_help();
        return;
    }

    let mut width = 1024u32;
    let mut height = 640u32;
    let mut frames = 1u32;
    let mut out = String::from("render.png");
    let mut mode = nova3d::RenderMode::Shaded;
    let mut ascii = false;
    let mut obj_path: Option<String> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--size" => {
                if let Some(v) = args.get(i + 1) {
                    if let Some((w, h)) = parse_size(v) {
                        width = w;
                        height = h;
                    }
                }
                i += 2;
            }
            "--frames" => {
                if let Some(v) = args.get(i + 1) {
                    frames = v.parse().unwrap_or(1);
                }
                i += 2;
            }
            "--out" => {
                if let Some(v) = args.get(i + 1) {
                    out = v.clone();
                }
                i += 2;
            }
            "--mode" => {
                if let Some(v) = args.get(i + 1) {
                    mode = match v.as_str() {
                        "depth" => nova3d::RenderMode::Depth,
                        "normals" => nova3d::RenderMode::Normals,
                        _ => nova3d::RenderMode::Shaded,
                    };
                }
                i += 2;
            }
            "--ascii" => {
                ascii = true;
                i += 1;
            }
            other if !other.starts_with("--") => {
                obj_path = Some(other.to_string());
                i += 1;
            }
            _ => i += 1,
        }
    }

    let aspect = width as f32 / height as f32;
    let renderer = Renderer::with_mode(width, height, mode);
    let triangle_count;

    if let Some(path) = &obj_path {
        println!("Loading OBJ: {path}");
        let mut mesh = match obj::load(path) {
            Ok(m) => m,
            Err(e) => {
                eprintln!("Failed to load '{path}': {e}");
                std::process::exit(1);
            }
        };
        obj::normalize_to_unit(&mut mesh, 1.6);
        triangle_count = mesh.triangle_count();

        let (scene, base_camera) = build_obj_scene(&mesh, aspect);
        render_sequence(&renderer, &scene, &base_camera, frames, &out, aspect, ascii);
    } else {
        let (scene, base_camera) = nova3d::showcase::showcase_scene(aspect);
        triangle_count = scene.triangle_count();
        render_sequence(&renderer, &scene, &base_camera, frames, &out, aspect, ascii);
    }

    println!(
        "Done. {width}x{height}, {triangle_count} triangles, {} frame(s).",
        frames.max(1)
    );
}

fn render_sequence(
    renderer: &Renderer,
    scene: &Scene,
    base_camera: &Camera,
    frames: u32,
    out: &str,
    aspect: f32,
    ascii: bool,
) {
    let frames = frames.max(1);

    if frames == 1 {
        let start = Instant::now();
        let fb = renderer.render(scene, base_camera);
        let render_ms = start.elapsed().as_secs_f32() * 1000.0;
        fb.save_png(out)
            .unwrap_or_else(|e| eprintln!("save error: {e}"));
        println!(
            "Rendered in {render_ms:.1} ms ({:.0} fps) -> {out}",
            1000.0 / render_ms.max(1e-6)
        );
        if ascii {
            let bg = scene.background.clamp().to_rgba_bytes();
            let report = nova3d::diagnostics::analyze(&fb, bg);
            println!("{}", report.to_text());
            println!("{}", nova3d::diagnostics::ascii_art(&fb, 80));
        }
        return;
    }

    // Orbit animation across N frames.
    let out_path = std::path::Path::new(out);
    let parent = out_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| std::path::Path::new("."));
    let frames_dir = parent.join("frames");
    let _ = std::fs::create_dir_all(&frames_dir);
    let total = Instant::now();
    for f in 0..frames {
        let t = f as f32 / frames as f32;
        let azimuth = t * std::f32::consts::TAU;
        let cam = Camera::orbital(
            base_camera.target,
            (base_camera.position - base_camera.target).length(),
            azimuth,
            0.35,
            base_camera.fov,
            aspect,
        );
        let start = Instant::now();
        let fb = renderer.render(scene, &cam);
        let ms = start.elapsed().as_secs_f32() * 1000.0;
        let path = frames_dir.join(format!("frame_{:03}.png", f));
        fb.save_png(&path)
            .unwrap_or_else(|e| eprintln!("save error: {e}"));
        println!("frame {f:>3}/{frames}: {ms:.0} ms -> {}", path.display());
    }
    println!(
        "Total: {:.2} s for {frames} frames",
        total.elapsed().as_secs_f32()
    );
}

/// Scene used when the user passes an OBJ file.
fn build_obj_scene(mesh: &nova3d::Mesh, aspect: f32) -> (Scene, Camera) {
    let mut scene = Scene::new();
    scene.background = Color::rgb(0.06, 0.07, 0.10);

    let tex = Texture::checker(
        256,
        12,
        Color::rgb(0.7, 0.7, 0.72),
        Color::rgb(0.3, 0.3, 0.32),
    );
    let ground_mat = Material::textured(tex);
    scene.add_object(
        Object::new(primitives::plane(20.0, 20.0, 1, 1), ground_mat)
            .with_transform(&Transform::at(Vec3::new(0.0, -1.6, 0.0))),
    );

    let mat = Material {
        albedo: Color::rgb(0.8, 0.8, 0.82),
        specular: Color::WHITE,
        shininess: 48.0,
        ..Material::default()
    };
    scene.add_object(
        Object::new(mesh.clone(), mat).with_transform(&Transform::at(Vec3::new(0.0, 0.0, 0.0))),
    );

    scene.add_light(Light::ambient(Color::rgb(0.3, 0.3, 0.34), 0.5));
    scene.add_light(Light::directional(
        Vec3::new(0.5, -1.0, 0.4),
        Color::rgb(1.0, 0.97, 0.9),
        1.2,
    ));
    scene.add_light(Light::point(
        Vec3::new(3.0, 3.0, 3.0),
        Color::rgb(0.6, 0.7, 1.0),
        1.6,
        16.0,
    ));

    let camera = Camera::orbital(Vec3::ZERO, 5.5, radians(30.0), 0.32, radians(45.0), aspect);
    (scene, camera)
}

fn parse_size(s: &str) -> Option<(u32, u32)> {
    let (w, h) = s.split_once('x')?;
    Some((w.parse().ok()?, h.parse().ok()?))
}

fn print_help() {
    println!("Nova 3D — software 3D renderer\n");
    println!("USAGE:");
    println!("  nova3d [OPTIONS] [OBJ_FILE]\n");
    println!("OPTIONS:");
    println!("  --size WxH    Output resolution (default 1024x640)");
    println!("  --out PATH    Output PNG path (default render.png)");
    println!("  --mode M      shaded (default) | depth | normals");
    println!("  --ascii       Print a frame report + ASCII preview to the terminal");
    println!("  --frames N    Render N orbiting frames into <out dir>/frames/");
    println!("  -h, --help    Show this help\n");
    println!("If no OBJ file is given, the built-in showcase scene is rendered.");
}
