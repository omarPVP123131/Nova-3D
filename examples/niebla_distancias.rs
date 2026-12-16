//! Fixed-camera fog evaluation scene: real CPU/GPU frames, not volumetric fog.
//! cargo run --features gpu --example niebla_distancias -- <output-dir>
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("use --features gpu");
}
#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use nova3d::math::{radians, Vec3};
    use nova3d::{
        fog::FogSettings, gpu_backend::GpuBackend, primitives, retro_style::RetroSettings,
    };
    use nova3d::{Camera, Color, Light, Material, Object, Scene, SoftwareBackend, Transform};
    use std::path::Path;
    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "niebla-temporal".to_string());
    std::fs::create_dir_all(&dir)?;
    let mut s = Scene::new();
    let mist = Color::rgb(0.36, 0.40, 0.40);
    s.background = mist;
    // A utilitarian test corridor with repeated fixed landmarks, not game art.
    fn block(s: &mut Scene, pos: Vec3, scale: Vec3, c: Color) {
        s.add_object(
            Object::new(primitives::cube(1.0), Material::matte(c))
                .with_transform(&Transform::at(pos).with_scale(scale)),
        );
    }
    let floor = Material::matte(Color::rgb(0.19, 0.20, 0.19));
    s.add_object(
        Object::new(primitives::plane(200., 120., 1, 1), floor)
            .with_transform(&Transform::at(Vec3::new(0., 0., -30.))),
    );
    for z in [2., -5., -12., -19., -26., -33., -40.] {
        for x in [-4.0, 4.0] {
            block(
                &mut s,
                Vec3::new(x, 2., z),
                Vec3::new(0.85, 4.0, 0.85),
                Color::rgb(0.27, 0.29, 0.27),
            );
            block(
                &mut s,
                Vec3::new(x, 0.2, z),
                Vec3::new(1.2, 0.4, 1.2),
                Color::rgb(0.17, 0.18, 0.17),
            );
        }
        block(
            &mut s,
            Vec3::new(0., 4., z),
            Vec3::new(8.8, 0.40, 0.65),
            Color::rgb(0.24, 0.26, 0.24),
        );
        for x in [-2.0, 2.0] {
            block(
                &mut s,
                Vec3::new(x, 0.015, z - 2.8),
                Vec3::new(0.1, 0.03, 4.0),
                Color::rgb(0.42, 0.42, 0.36),
            );
        }
    }
    // Foreground reference keeps texture/contrast visible close to camera.
    block(
        &mut s,
        Vec3::new(-1.7, 0.55, 3.2),
        Vec3::new(1.15, 1.1, 1.15),
        Color::rgb(0.25, 0.22, 0.18),
    );
    block(
        &mut s,
        Vec3::new(1.45, 0.38, -5.),
        Vec3::new(0.8, 0.76, 0.8),
        Color::rgb(0.28, 0.24, 0.19),
    );
    s.add_light(Light::ambient(Color::WHITE, 0.72));
    s.add_light(Light::directional(
        Vec3::new(-0.5, -1., -0.2),
        Color::rgb(0.85, 0.90, 0.88),
        0.46,
    ));
    let mut camera = Camera::new(
        Vec3::new(0., 1.9, 8.),
        Vec3::new(0., 1.7, -10.),
        radians(67.),
        16.0 / 9.0,
    );
    camera.near = 0.1;
    camera.far = 100.;
    let (w, h) = (480, 270);
    let cpu = SoftwareBackend::new(w, h);
    let gpu = GpuBackend::new(w, h).map_err(std::io::Error::other)?;
    let retro = RetroSettings::default(); // Isolate the fog; no snap or dithering.
    println!(
        "adaptador={} escena fija 480x270, sin dither ni snap",
        gpu.adapter_info
    );
    for i in 0..=24 {
        // An optically denser fog grows and fades slowly; frame 0 = fog disabled.
        let opacity = (0.5 - 0.5 * (std::f32::consts::TAU * (i as f32) / 48.).cos()).min(1.0);
        let fog = FogSettings {
            enabled: true,
            color: mist,
            start: 4.,
            end: 30.,
            opacity,
        };
        let a = cpu.render_scene_with_effects(&s, &camera, retro, fog);
        let b = gpu.render_with_effects(&s, &camera, retro, fog);
        let diff: u64 = a
            .pixels
            .iter()
            .zip(&b.pixels)
            .map(|(x, y)| {
                (0..3)
                    .map(|k| x.color[k].abs_diff(y.color[k]) as u64)
                    .sum::<u64>()
            })
            .sum();
        println!(
            "frame={i:02} opacity={opacity:.3} diff={:.4}/255",
            diff as f64 / (w * h * 3) as f64
        );
        a.save_png(Path::new(&dir).join(format!("cpu-{i:02}.png")))
            .map_err(std::io::Error::other)?;
        b.save_png(Path::new(&dir).join(format!("gpu-{i:02}.png")))
            .map_err(std::io::Error::other)?;
    }
    Ok(())
}
