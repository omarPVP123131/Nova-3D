#![allow(clippy::all)]
//! Nova 3D — ventana optimizada con sombras dinámicas + backface culling.
//!
//!   cargo run --release --example window_demo              # Medium (sombras)
//!   cargo run --release --example window_demo -- legacy    # CPU antiguo / 320x240
//!   cargo run --release --example window_demo -- low       # bajo
//!   cargo run --release --example window_demo -- high      # 640x480 + PCF 3x3
//!   cargo run --release --example window_demo -- ultra     # 800x600 + PCF 3x3
//!
//! Controles: W/A/S/D · Espacio/Shift · Click+drag mirar · ESC salir
//! Ahora hay un cubo morado orbitando — mira su sombra moverse por el suelo.

use minifb::{Key, MouseMode, Scale, Window, WindowOptions};
use nova3d::math::{radians, Mat4, Vec3};
use nova3d::primitives;
use nova3d::quality::{QualityPreset, QualitySettings};
use nova3d::shadow;
use nova3d::texture::FilterMode;
use nova3d::ShadeMode;
use nova3d::{Camera, Color, Light, Material, Object, Renderer, Scene, SoftwareBackend, Transform};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let selected = args.iter().find(|a| !a.starts_with("--"));
    let legacy = selected
        .map(|s| s.eq_ignore_ascii_case("legacy"))
        .unwrap_or(false);
    let preset = selected
        .map(|s| QualityPreset::parse(s))
        .unwrap_or(QualityPreset::Medium);
    let qs = if legacy {
        QualitySettings::legacy()
    } else {
        preset.settings()
    };
    let label = if legacy { "Legacy" } else { preset.label() };
    let frame_limit = args.iter().find_map(|s| {
        s.strip_prefix("--frames=")
            .and_then(|n| n.parse::<u64>().ok())
    });
    let (w, h) = (qs.width as usize, qs.height as usize);
    let aspect = w as f32 / h as f32;

    println!(
        "Nova 3D [{}] {}x{} shadows={}",
        label, qs.width, qs.height, qs.shadows
    );

    let scale = if w <= 480 { Scale::X2 } else { Scale::X1 };
    let mut window = Window::new(
        "Nova 3D",
        w,
        h,
        WindowOptions {
            scale,
            resize: false,
            ..Default::default()
        },
    )
    .expect("No se pudo abrir la ventana");

    if legacy {
        window.set_target_fps(60);
    }

    // ---- Escena optimizada (polígonos reducidos) ----
    let mut scene = Scene::new();
    scene.background = Color::rgb(0.04, 0.05, 0.08);

    // Suelo.
    let ground_tex = nova3d::texture::Texture::checker(
        if legacy { 64 } else { 128 },
        8,
        Color::rgb(0.18, 0.18, 0.22),
        Color::rgb(0.55, 0.55, 0.6),
    );
    let mut ground_mat = Material::textured(ground_tex);
    ground_mat.shininess = 8.0;
    scene.add_object(Object::new(primitives::plane(20.0, 20.0, 1, 1), ground_mat));

    // Esfera (24x12 = 576 triángulos, antes era 48x32 = 3072).
    let sphere_tex = nova3d::texture::Texture::checker(
        if legacy { 64 } else { 128 },
        8,
        Color::rgb(0.95, 0.35, 0.25),
        Color::rgb(0.95, 0.95, 0.95),
    );
    let sphere_mat = Material {
        diffuse_texture: Some(sphere_tex),
        specular: Color::WHITE,
        shininess: 64.0,
        ..Material::default()
    };
    scene.add_object(
        Object::new(
            primitives::sphere(
                1.4,
                if legacy { 12 } else { 24 },
                if legacy { 6 } else { 12 },
            ),
            sphere_mat,
        )
        .with_transform(&Transform::at(Vec3::new(0.0, 1.4, 0.0))),
    );

    // Cubo azul.
    scene.add_object(
        Object::new(
            primitives::cube(1.0),
            Material::shiny(Color::rgb(0.25, 0.55, 0.95), 48.0),
        )
        .with_transform(&Transform::at(Vec3::new(-3.0, 0.5, 0.5))),
    );

    // Toroide dorado (20x10 = 400 triángulos, antes era 40x20 = 1600).
    let torus_mat = Material {
        albedo: Color::rgb(0.9, 0.7, 0.25),
        specular: Color::WHITE,
        shininess: 96.0,
        ..Material::default()
    };
    scene.add_object(
        Object::new(
            primitives::torus(
                0.7,
                0.25,
                if legacy { 12 } else { 20 },
                if legacy { 6 } else { 10 },
            ),
            torus_mat,
        )
        .with_transform(&Transform::at(Vec3::new(3.0, 0.7, -0.5))),
    );

    // Cubo morado orbitando — su sombra se mueve por el suelo.
    let orbit_mat = Material::shiny(Color::rgb(0.6, 0.2, 0.9), 64.0);
    let orbit_idx = scene.objects.len();
    scene.add_object(
        Object::new(primitives::cube(0.5), orbit_mat)
            .with_transform(&Transform::at(Vec3::new(3.0, 2.0, 0.0))),
    );

    // 5 cubos de colores.
    for i in 0..5u32 {
        let angle = i as f32 * std::f32::consts::TAU / 5.0;
        let pos = Vec3::new(angle.cos() * 5.0, 0.4, angle.sin() * 5.0);
        let hue = i as f32 / 5.0;
        let mat = Material::shiny(
            Color::rgb(0.2 + 0.7 * hue, 0.5 + 0.3 * (1.0 - hue), 0.9 - 0.5 * hue),
            32.0,
        );
        scene.add_object(
            Object::new(primitives::cube(0.6), mat).with_transform(&Transform::at(pos)),
        );
    }

    // Luces.
    scene.add_light(Light::ambient(Color::rgb(0.25, 0.27, 0.32), 0.6));
    scene.add_light(Light::directional(
        Vec3::new(0.4, -1.0, 0.35),
        Color::rgb(1.0, 0.96, 0.88),
        1.15,
    ));
    scene.add_light(Light::point(
        Vec3::new(-2.5, 4.0, 3.5),
        Color::rgb(1.0, 0.75, 0.4),
        2.2,
        14.0,
    ));

    if legacy {
        for object in &mut scene.objects {
            object.material.shade_mode = ShadeMode::Gouraud;
            object.material.filter = FilterMode::Nearest;
        }
    }

    // ---- Renderers con BACKFACE CULLING ----
    let backend = SoftwareBackend {
        msaa: qs.msaa,
        cull_backfaces: true, // ← elimina ~50% de triángulos (back faces)
        cull_frustum: true,
        ..SoftwareBackend::new(qs.width, qs.height)
    };
    let renderer = Renderer::with_backend(qs.width, qs.height, Box::new(backend));

    let shadow_renderer = if qs.shadows {
        Some(Renderer::new(
            qs.shadow_map_size,
            qs.shadow_map_size * 3 / 4,
        ))
    } else {
        None
    };

    let light_dir = Vec3::new(0.4, -1.0, 0.35).normalize();
    let light_pos = Vec3::ZERO - light_dir * 15.0;
    let light_cam = Camera::new(light_pos, Vec3::new(0.0, 0.5, 0.0), 1.0, 4.0 / 3.0);
    let light_vp = light_cam.view_projection();

    let mut buffer: Vec<u32> = vec![0; w * h];

    // ---- Cámara FPS ----
    let mut yaw = if legacy { 0.0 } else { radians(35.0_f32) };
    let mut pitch = if legacy { -0.15_f32 } else { 0.2_f32 };
    let mut cam_pos = Vec3::new(0.0, 2.5, 9.0);
    let move_speed = 0.08;
    let look_speed = 0.003;

    let mut prev_mouse = window.get_mouse_pos(MouseMode::Pass).map(|(x, y)| (x, y));
    let mut frame: u64 = 0;
    let start = std::time::Instant::now();

    while window.is_open() && frame_limit.map_or(true, |n| frame < n) {
        if window.is_key_down(Key::Escape) {
            break;
        }

        // Mouse look.
        let cur = window.get_mouse_pos(MouseMode::Pass).map(|(x, y)| (x, y));
        if window.get_mouse_down(minifb::MouseButton::Left) {
            if let (Some(c), Some(p)) = (cur, prev_mouse) {
                yaw -= (c.0 - p.0) * look_speed;
                pitch = (pitch + (c.1 - p.1) * look_speed).clamp(-1.5, 1.5);
            }
        }
        prev_mouse = cur;

        // WASD.
        let fwd = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
        let right = Vec3::new(yaw.cos(), 0.0, -yaw.sin());
        if window.is_key_down(Key::W) {
            cam_pos += fwd * move_speed;
        }
        if window.is_key_down(Key::S) {
            cam_pos -= fwd * move_speed;
        }
        if window.is_key_down(Key::A) {
            cam_pos -= right * move_speed;
        }
        if window.is_key_down(Key::D) {
            cam_pos += right * move_speed;
        }
        if window.is_key_down(Key::Space) {
            cam_pos.y += move_speed;
        }
        if window.is_key_down(Key::LeftShift) {
            cam_pos.y -= move_speed;
        }

        // ---- Cubo morado orbitando (sombra dinámica) ----
        let t = start.elapsed().as_secs_f32();
        let orbit_angle = t * 0.6;
        let orbit_r = 3.0 + (t * 0.3).sin() * 0.5; // radio variable
        let orbit_y = 2.0 + (t * 1.5).sin() * 0.5; // altura variable
        scene.objects[orbit_idx].transform = Mat4::translation(Vec3::new(
            orbit_angle.cos() * orbit_r,
            orbit_y,
            orbit_angle.sin() * orbit_r,
        ));

        // ---- Cámara ----
        let cos_p = pitch.cos();
        let dir = Vec3::new(-yaw.sin() * cos_p, pitch.sin(), -yaw.cos() * cos_p);
        let camera = Camera::new(cam_pos, cam_pos + dir, radians(60.0), aspect);

        // ---- Render principal ----
        let mut fb = renderer.render(&scene, &camera);

        // ---- Sombras en tiempo real ----
        if let Some(sr) = shadow_renderer.as_ref() {
            if qs.shadows {
                let sfb = sr.render(&scene, &light_cam);
                let sd: Vec<f32> = sfb.pixels.iter().map(|p| p.depth).collect();
                if let Some(inv) = camera.view_projection().invert() {
                    shadow::apply_shadows(
                        &mut fb,
                        &sd,
                        qs.shadow_map_size,
                        qs.shadow_map_size * 3 / 4,
                        &light_vp,
                        &inv,
                        0.005,
                        qs.pcf_samples,
                        qs.shadow_darkness,
                    );
                }
            }
        }

        // ---- Copiar a ventana ----
        for (i, px) in fb.pixels.iter().enumerate() {
            buffer[i] =
                ((px.color[0] as u32) << 16) | ((px.color[1] as u32) << 8) | px.color[2] as u32;
        }
        window.update_with_buffer(&buffer, w, h).unwrap();

        // ---- FPS ----
        frame += 1;
        if frame % 15 == 0 {
            let el = start.elapsed().as_secs_f32().max(0.001);
            let fps = frame as f32 / el;
            let sh = if qs.shadows { "ON" } else { "OFF" };
            window.set_title(&format!(
                "Nova 3D [{}] {:.0} FPS | {}x{} | shadows {} | BF-cull | WASD+Click",
                label, fps, qs.width, qs.height, sh,
            ));
        }
    }
    println!("Ventana cerrada tras {} frames.", frame);
}
