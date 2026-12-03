//! CPU and wgpu moving texture diagnostic (not a universal parity test).
//! Usage: cargo run --release --features gpu --example visualizar_textura_oblicua -- OUTPUT_DIR
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("Requiere la feature gpu");
}

#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use nova3d::gpu_backend::GpuBackend;
    use nova3d::math::{Quat, Vec3};
    use nova3d::retro_style::RetroSettings;
    use nova3d::texture::{FilterMode, TextureQuality};
    use nova3d::{
        primitives, Camera, Color, Light, Material, Object, Scene, SoftwareBackend, Texture,
        Transform,
    };
    use std::{fmt::Write, path::PathBuf};
    let out = PathBuf::from(std::env::args().nth(1).ok_or("OUTPUT_DIR required")?);
    std::fs::create_dir_all(&out)?;
    let (w, h) = (256, 192);
    let cpu = SoftwareBackend::new(w, h);
    let gpu = GpuBackend::new(w, h).map_err(std::io::Error::other)?;
    let camera = Camera::new(
        Vec3::new(0., 0., 6.),
        Vec3::ZERO,
        50f32.to_radians(),
        w as f32 / h as f32,
    );
    let mut scene = Scene::new();
    scene.background = Color::rgb(0.1, 0.14, 0.18);
    scene.add_light(Light::ambient(Color::WHITE, 1.));
    let mut material = Material::pixel_art(Texture::checker(
        64,
        8,
        Color::rgb(0.95, 0.15, 0.1),
        Color::rgb(1., 0.9, 0.2),
    ));
    let mut csv = String::from("filter,mipmaps,frame,mean_rgb,max_channel,pixels_over_24\n");
    println!(
        "adapter={} 256x192 camera_fixed frames_per_setting=24",
        gpu.adapter_info
    );
    for filter in [FilterMode::Nearest, FilterMode::Bilinear] {
        for mips in [false, true] {
            let quality = TextureQuality {
                mipmaps: mips,
                anisotropic_4x: false,
            };
            gpu.set_texture_quality(quality);
            material.filter = filter;
            let mut worst_mean = 0f64;
            let mut worst_max = 0u8;
            let mut worst_high = 0usize;
            for i in 0..24 {
                let t = i as f32 / 23.;
                let transform =
                    Transform::at(Vec3::new(-0.5 + t, 0., 0.4 - 1.2 * t)).with_rotation(
                        Quat::from_axis_angle(Vec3::new(0., 1., 0.), -0.55 + 1.1 * t),
                    );
                scene.objects =
                    vec![Object::new(primitives::cube(2.2), material.clone())
                        .with_transform(&transform)];
                let a = cpu.render_scene_with_texture_quality(
                    &scene,
                    &camera,
                    RetroSettings::default(),
                    Default::default(),
                    quality,
                );
                let b = gpu.render_with_effects(
                    &scene,
                    &camera,
                    RetroSettings::default(),
                    Default::default(),
                );
                let mut sum = 0u64;
                let mut max = 0u8;
                let mut high = 0usize;
                for (x, y) in a.pixels.iter().zip(&b.pixels) {
                    let d = [
                        x.color[0].abs_diff(y.color[0]),
                        x.color[1].abs_diff(y.color[1]),
                        x.color[2].abs_diff(y.color[2]),
                    ];
                    sum += d.iter().map(|&n| u64::from(n)).sum::<u64>();
                    let m = *d.iter().max().unwrap();
                    max = max.max(m);
                    high += usize::from(m > 24);
                }
                let mean = sum as f64 / (w * h * 3) as f64;
                worst_mean = worst_mean.max(mean);
                worst_max = worst_max.max(max);
                worst_high = worst_high.max(high);
                writeln!(csv, "{filter:?},{mips},{i},{mean:.6},{max},{high}")?;
                if filter == FilterMode::Bilinear && mips {
                    a.save_png(out.join(format!("cpu-{i:03}.png")))?;
                    b.save_png(out.join(format!("gpu-{i:03}.png")))?;
                }
            }
            println!("{filter:?} mips={mips}: worst mean={worst_mean:.4}/255 worst component={worst_max} max pixels >24={worst_high}");
        }
    }
    std::fs::write(out.join("resultados.csv"), csv)?;
    Ok(())
}
