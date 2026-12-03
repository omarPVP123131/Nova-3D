//! Run with an actual or software adapter: cargo test --features gpu --test gpu_movimiento_occlusion -- --ignored --test-threads=1 --nocapture
#![cfg(feature = "gpu")]
use nova3d::gpu_backend::GpuBackend;
use nova3d::math::Vec3;
use nova3d::retro_style::RetroSettings;
use nova3d::texture::{FilterMode, TextureQuality};
use nova3d::{
    primitives, Backend, Camera, Color, Light, Material, Object, Scene, SoftwareBackend, Texture,
    Transform,
};

#[test]
#[ignore = "requires a real or software wgpu adapter"]
fn moving_texture_and_non_coplanar_overlap_match_and_obey_depth_order() {
    let (w, h) = (192, 144);
    let gpu = GpuBackend::new(w, h).expect("wgpu adapter required");
    eprintln!("adapter: {}", gpu.adapter_info);
    let cpu = SoftwareBackend::new(w, h);
    let camera = Camera::new(
        Vec3::new(0., 0., 6.),
        Vec3::ZERO,
        50f32.to_radians(),
        w as f32 / h as f32,
    );
    let mut scene = Scene::new();
    scene.add_light(Light::ambient(Color::WHITE, 1.));
    let far = Object::new(
        primitives::cube(3.),
        Material::matte(Color::rgb(0.1, 0.2, 0.9)),
    )
    .with_transform(&Transform::at(Vec3::new(0., 0., -1.8)));
    let mut material = Material::pixel_art(Texture::checker(
        64,
        8,
        Color::rgb(0.95, 0.15, 0.1),
        Color::rgb(1., 0.9, 0.2),
    ));
    material.filter = FilterMode::Bilinear;
    let mut near = Object::new(primitives::cube(1.6), material)
        .with_transform(&Transform::at(Vec3::new(-0.55, 0., 0.6)));
    let mut worst = 0f64;
    for mips in [false, true] {
        let quality = TextureQuality {
            mipmaps: mips,
            anisotropic_4x: false,
        };
        gpu.set_texture_quality(quality);
        for i in 0..24 {
            near.transform.m[3] = -0.55 + i as f32 * 1.1 / 23.;
            scene.objects = vec![far.clone(), near.clone()];
            let a = cpu.render_scene_with_texture_quality(
                &scene,
                &camera,
                RetroSettings::default(),
                Default::default(),
                quality,
            );
            let b = gpu.render_scene(&scene, &camera);
            scene.objects.reverse();
            let ar = cpu.render_scene_with_texture_quality(
                &scene,
                &camera,
                RetroSettings::default(),
                Default::default(),
                quality,
            );
            let br = gpu.render_scene(&scene, &camera);
            assert_eq!(
                a.hash(),
                ar.hash(),
                "CPU depth depends on draw order, mips={mips} frame={i}"
            );
            assert_eq!(
                b.hash(),
                br.hash(),
                "GPU depth depends on draw order, mips={mips} frame={i}"
            );
            let mut total = 0u64;
            let mut high = 0;
            let mut red = 0;
            let mut blue = 0;
            for y in 35..109 {
                for x in 45..147 {
                    let idx = (y * w + x) as usize;
                    let ca = a.pixels[idx].color;
                    let cb = b.pixels[idx].color;
                    let d = (0..3)
                        .map(|c| ca[c].abs_diff(cb[c]) as u64)
                        .collect::<Vec<_>>();
                    total += d.iter().sum::<u64>();
                    if *d.iter().max().unwrap() > 20 {
                        high += 1;
                    }
                    if ca[0] > 100 && (ca[0] as u16) > (ca[2] as u16) * 2 {
                        red += 1;
                    }
                    if ca[2] > 100 && (ca[2] as u16) > (ca[0] as u16) * 2 {
                        blue += 1;
                    }
                }
            }
            let mean = total as f64 / (74. * 102. * 3.);
            worst = worst.max(mean);
            assert!(
                red > 300 && blue > 100,
                "test must show both front texture and rear object: red={red}, blue={blue}"
            );
            assert!(
                mean < 3.0 && high < 300,
                "local mismatch: frame={i}, mips={mips}, mean={mean:.3}, high={high}"
            );
        }
    }
    eprintln!("worst local mean RGB={worst:.4}/255 across 48 frames");
}
