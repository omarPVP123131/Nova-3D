#[path = "../examples/materiales_shared/mod.rs"]
mod fixture;
use nova3d::retro_style::RetroSettings;
use nova3d::texture::{FilterMode, TextureQuality};
use nova3d::SoftwareBackend;
fn changed(a: &nova3d::Framebuffer, b: &nova3d::Framebuffer) -> usize {
    a.pixels
        .iter()
        .zip(&b.pixels)
        .filter(|(x, y)| (0..3).any(|i| x.color[i].abs_diff(y.color[i]) >= 3))
        .count()
}
#[test]
fn quality_requires_mipmaps_and_changes_oblique_floor() {
    let (s, c) = fixture::scene(FilterMode::Bilinear);
    let cpu = SoftwareBackend::new(128, 96);
    let r = RetroSettings::default();
    let fog = fixture::fog();
    let base = cpu.render_scene_with_effects(&s, &c, r, fog);
    let off = cpu.render_scene_with_texture_quality(
        &s,
        &c,
        r,
        fog,
        TextureQuality {
            mipmaps: false,
            anisotropic_4x: true,
        },
    );
    assert_eq!(changed(&base, &off), 0);
    let a = cpu.render_scene_with_texture_quality(
        &s,
        &c,
        r,
        fog,
        TextureQuality {
            mipmaps: true,
            anisotropic_4x: false,
        },
    );
    let b = cpu.render_scene_with_texture_quality(
        &s,
        &c,
        r,
        fog,
        TextureQuality {
            mipmaps: true,
            anisotropic_4x: true,
        },
    );
    assert!(changed(&a, &b) > 100);
}
#[cfg(feature = "gpu")]
#[test]
#[ignore = "requires wgpu adapter"]
fn quality_cpu_gpu_moving_textures_and_toggle() {
    use nova3d::gpu_backend::GpuBackend;
    let gpu = GpuBackend::new(128, 96).unwrap();
    let mut cpu = SoftwareBackend::new(128, 96);
    eprintln!("adapter {}", gpu.adapter_info);
    for filter in [FilterMode::Nearest, FilterMode::Bilinear] {
        let (mut s, mut c) = fixture::scene(filter);
        let lc = fixture::light_camera(&mut s, 0.);
        fixture::configure_cpu(&mut cpu, fixture::cpu_map(&s, &lc), &lc);
        gpu.render_shadow_map_on_gpu(
            &s,
            lc.view_projection(),
            fixture::MAP,
            fixture::MAP,
            fixture::BIAS,
            fixture::PCF,
            fixture::DARKNESS,
        );
        for dz in [0., -0.07] {
            c.position.z = 6. + dz;
            c.target.z = -8. + dz;
            for aniso in [false, true] {
                let q = TextureQuality {
                    mipmaps: true,
                    anisotropic_4x: aniso,
                };
                gpu.set_texture_quality(q);
                let a = cpu.render_scene_with_texture_quality(
                    &s,
                    &c,
                    RetroSettings::default(),
                    fixture::fog(),
                    q,
                );
                let b = gpu.render_with_effects(&s, &c, RetroSettings::default(), fixture::fog());
                let sum: u64 = a
                    .pixels
                    .iter()
                    .zip(&b.pixels)
                    .map(|(x, y)| {
                        (0..3)
                            .map(|i| x.color[i].abs_diff(y.color[i]) as u64)
                            .sum::<u64>()
                    })
                    .sum();
                let e = sum as f64 / (128. * 96. * 3.);
                eprintln!("{filter:?} aniso={aniso} dz={dz} mean={e:.4}");
                assert!(e < 3.0);
            }
        }
    }
    let (s, c) = fixture::scene(FilterMode::Bilinear);
    gpu.set_texture_quality(TextureQuality {
        mipmaps: true,
        anisotropic_4x: true,
    });
    let aniso = gpu.render_with_effects(&s, &c, RetroSettings::default(), fixture::fog());
    gpu.set_texture_settings(nova3d::texture::TextureSettings { mipmaps: true });
    let reset = gpu.render_with_effects(&s, &c, RetroSettings::default(), fixture::fog());
    gpu.set_texture_quality(TextureQuality {
        mipmaps: true,
        anisotropic_4x: false,
    });
    let normal = gpu.render_with_effects(&s, &c, RetroSettings::default(), fixture::fog());
    assert!(changed(&aniso, &reset) > 100);
    assert_eq!(changed(&reset, &normal), 0);
}

fn frontal_scene() -> (nova3d::Scene, nova3d::Camera) {
    use nova3d::math::{Vec2, Vec3};
    use nova3d::mesh::Vertex;
    use nova3d::{Camera, Color, Light, Material, Mesh, Object, Scene, Texture};
    let n = Vec3::new(0., 0., 1.);
    let vertices = vec![
        Vertex::new(Vec3::new(-1., -1., 0.), n, Vec2::new(0., 0.)),
        Vertex::new(Vec3::new(1., -1., 0.), n, Vec2::new(1., 0.)),
        Vertex::new(Vec3::new(1., 1., 0.), n, Vec2::new(1., 1.)),
        Vertex::new(Vec3::new(-1., 1., 0.), n, Vec2::new(0., 1.)),
    ];
    let mut s = Scene::new();
    let mut mat = Material::textured(Texture::checker(256, 32, Color::WHITE, Color::BLACK));
    mat.filter = FilterMode::Bilinear;
    s.add_object(Object::new(
        Mesh::new(vertices, vec![0, 1, 2, 0, 2, 3]),
        mat,
    ));
    s.add_light(Light::ambient(Color::WHITE, 1.));
    (
        s,
        Camera::orthographic(Vec3::new(0., 0., 4.), Vec3::ZERO, 1., 1., 0.1, 20.),
    )
}
#[test]
fn four_taps_do_not_alter_isotropic_frontal_minification() {
    let (s, c) = frontal_scene();
    let cpu = SoftwareBackend::new(64, 64);
    let render = |aniso| {
        cpu.render_scene_with_texture_quality(
            &s,
            &c,
            RetroSettings::default(),
            Default::default(),
            TextureQuality {
                mipmaps: true,
                anisotropic_4x: aniso,
            },
        )
    };
    let a = render(false);
    let b = render(true);
    assert!(a.pixels.iter().any(|p| p.color[0] > 100));
    assert_eq!(
        a.pixels.iter().map(|p| p.color).collect::<Vec<_>>(),
        b.pixels.iter().map(|p| p.color).collect::<Vec<_>>()
    );
}
#[cfg(feature = "gpu")]
#[test]
#[ignore = "requires wgpu adapter"]
fn four_taps_and_legacy_settings_leave_frontal_isotropic_texture_unchanged() {
    use nova3d::gpu_backend::GpuBackend;
    use nova3d::texture::TextureSettings;
    let (s, c) = frontal_scene();
    let gpu = GpuBackend::new(64, 64).unwrap();
    let render = || gpu.render_with_effects(&s, &c, RetroSettings::default(), Default::default());
    gpu.set_texture_quality(TextureQuality {
        mipmaps: true,
        anisotropic_4x: false,
    });
    let a = render();
    gpu.set_texture_quality(TextureQuality {
        mipmaps: true,
        anisotropic_4x: true,
    });
    let b = render();
    gpu.set_texture_settings(TextureSettings { mipmaps: true });
    let d = render();
    let px = |f: &nova3d::Framebuffer| f.pixels.iter().map(|p| p.color).collect::<Vec<_>>();
    assert!(a.pixels.iter().any(|p| p.color[0] > 100));
    assert_eq!(px(&a), px(&b));
    assert_eq!(px(&a), px(&d));
}
