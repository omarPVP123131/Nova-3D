#[path = "../examples/materiales_shared/mod.rs"]
mod fixture;
use nova3d::light_shadows::{validate, LightShadow};
use nova3d::math::{Mat4, Vec3};
use nova3d::retro_style::RetroSettings;
use nova3d::texture::{FilterMode, TextureQuality};
use nova3d::{Color, Light, SoftwareBackend};
fn scene() -> (nova3d::Scene, nova3d::Camera) {
    let (mut s, c) = fixture::scene(FilterMode::Bilinear);
    s.lights = vec![
        Light::ambient(Color::WHITE, 0.2),
        Light::point(Vec3::new(-2., 3., 3.), Color::rgb(1., 0., 0.), 0.8, 15.),
        Light::point(Vec3::new(2., 3., 3.), Color::rgb(0., 0., 1.), 0.8, 15.),
    ];
    (s, c)
}
fn synthetic(index: usize, depth: f32) -> LightShadow {
    let mut m = Mat4::identity();
    m.m[0] = 0.1;
    m.m[5] = 0.1;
    m.m[10] = 0.03;
    LightShadow {
        light_index: index,
        depth: vec![depth; 16 * 16],
        width: 16,
        height: 16,
        light_vp: m,
        bias: 0.001,
        pcf: 1,
        darkness: 1.,
    }
}
fn rgb_at(f: &nova3d::Framebuffer, i: usize) -> [u8; 4] {
    f.pixels[i].color
}
fn run(
    cpu: &SoftwareBackend,
    s: &nova3d::Scene,
    c: &nova3d::Camera,
    m: &[LightShadow],
) -> nova3d::Framebuffer {
    cpu.render_scene_with_light_shadows(
        s,
        c,
        RetroSettings::default(),
        Default::default(),
        TextureQuality::default(),
        m,
    )
    .unwrap()
}
#[test]
fn validates_parameters_and_independent_color_contributions() {
    let (s, c) = scene();
    let cpu = SoftwareBackend::new(128, 96);
    let clear = run(&cpu, &s, &c, &[synthetic(1, 1.), synthetic(2, 1.)]);
    let red_off = run(&cpu, &s, &c, &[synthetic(1, 0.), synthetic(2, 1.)]);
    let blue_off = run(&cpu, &s, &c, &[synthetic(1, 1.), synthetic(2, 0.)]);
    let both = run(&cpu, &s, &c, &[synthetic(1, 0.), synthetic(2, 0.)]);
    let mut count = 0;
    for i in 0..clear.pixels.len() {
        let c = rgb_at(&clear, i);
        let r = rgb_at(&red_off, i);
        let b = rgb_at(&blue_off, i);
        let d = rgb_at(&both, i);
        if c[0] > r[0] + 10
            && c[2] > b[2] + 10
            && r[2].abs_diff(c[2]) <= 1
            && b[0].abs_diff(c[0]) <= 1
            && d[0] > 0
            && d[2] > 0
        {
            count += 1;
        }
    }
    assert!(
        count > 100,
        "shadows must affect only their light and retain ambient, count {count}"
    );
    assert!(validate(&s, &[synthetic(0, 0.)]).is_err());
    assert!(validate(&s, &[synthetic(1, 0.), synthetic(1, 1.)]).is_err());
    let mut bad = synthetic(1, 0.);
    bad.depth.pop();
    assert!(validate(&s, &[bad]).is_err());
}
#[cfg(feature = "gpu")]
#[test]
#[ignore = "requires wgpu adapter"]
fn gpu_two_maps_match_and_can_be_disabled() {
    use nova3d::gpu_backend::GpuBackend;
    let (s, c) = scene();
    let cpu = SoftwareBackend::new(128, 96);
    let gpu = GpuBackend::new(128, 96).unwrap();
    eprintln!("adapter {}", gpu.adapter_info);
    for a in [0., 1.] {
        for b in [0., 1.] {
            let maps = [synthetic(1, a), synthetic(2, b)];
            let cpu_img = run(&cpu, &s, &c, &maps);
            gpu.set_per_light_shadows(&s, &maps).unwrap();
            assert!(gpu.shadows_enabled());
            let gpu_img =
                gpu.render_with_effects(&s, &c, RetroSettings::default(), Default::default());
            let sum: u64 = cpu_img
                .pixels
                .iter()
                .zip(&gpu_img.pixels)
                .map(|(x, y)| {
                    (0..3)
                        .map(|j| x.color[j].abs_diff(y.color[j]) as u64)
                        .sum::<u64>()
                })
                .sum();
            let err = sum as f64 / (128. * 96. * 3.);
            eprintln!("map1={a} map2={b} mean={err:.4}");
            assert!(err < 2.0);
        }
    }
    gpu.clear_shadows();
    assert!(!gpu.shadows_enabled());
}

#[cfg(feature = "gpu")]
#[path = "../examples/sombras_multiples_shared/mod.rs"]
mod real;
#[cfg(feature = "gpu")]
#[test]
#[ignore = "requires wgpu adapter"]
fn independently_generated_dynamic_maps_match_and_both_contribute() {
    use nova3d::gpu_backend::GpuBackend;
    let (mut scene, camera) = real::scene();
    let cpu = SoftwareBackend::new(128, 96);
    let gpu = GpuBackend::new(128, 96).unwrap();
    let q = TextureQuality {
        mipmaps: true,
        anisotropic_4x: true,
    };
    gpu.set_texture_quality(q);
    let retro = RetroSettings::default();
    let mut first_mask = Vec::new();
    let mut last_mask = Vec::new();
    for phase in [-1.2, 1.2] {
        let maps = real::maps(&mut scene, phase);
        assert!(maps
            .iter()
            .all(|m| m.depth.iter().filter(|d| **d < 0.999).count() > 100));
        let render = |m: &[LightShadow]| {
            cpu.render_scene_with_light_shadows(&scene, &camera, retro, real::fog(), q, m)
                .unwrap()
        };
        let full = render(&maps);
        let a = render(&maps[..1]);
        let b = render(&maps[1..]);
        let plain = render(&[]);
        let dif = |x: &nova3d::Framebuffer, y: &nova3d::Framebuffer| {
            x.pixels
                .iter()
                .zip(&y.pixels)
                .filter(|(a, b)| (0..3).any(|i| a.color[i].abs_diff(b.color[i]) > 4))
                .count()
        };
        eprintln!(
            "phase={phase} light1={} light2={} add1={} add2={}",
            dif(&plain, &a),
            dif(&plain, &b),
            dif(&full, &a),
            dif(&full, &b)
        );
        assert!(
            dif(&plain, &a) > 40
                && dif(&plain, &b) > 40
                && dif(&full, &a) > 30
                && dif(&full, &b) > 30
        );
        let specs: Vec<_> = maps.iter().map(LightShadow::spec).collect();
        gpu.render_per_light_shadow_maps_on_gpu(&scene, &specs)
            .unwrap();
        let g = gpu.render_with_effects(&scene, &camera, retro, real::fog());
        let sum: u64 = full
            .pixels
            .iter()
            .zip(&g.pixels)
            .map(|(x, y)| {
                (0..3)
                    .map(|i| x.color[i].abs_diff(y.color[i]) as u64)
                    .sum::<u64>()
            })
            .sum();
        let mean = sum as f64 / (128. * 96. * 3.);
        eprintln!("independent maps phase={phase} mean={mean:.4}");
        assert!(mean < 3.);
        let mask: Vec<_> = plain
            .pixels
            .iter()
            .zip(&a.pixels)
            .map(|(x, y)| (0..3).any(|i| x.color[i].abs_diff(y.color[i]) > 4))
            .collect();
        if phase < 0. {
            first_mask = mask;
        } else {
            last_mask = mask;
        }
    }
    assert!(
        first_mask
            .iter()
            .zip(&last_mask)
            .filter(|(a, b)| a != b)
            .count()
            > 40,
        "moving light should move shadow"
    );
}

#[cfg(feature = "gpu")]
#[test]
#[ignore = "requires wgpu adapter"]
fn per_light_validation_is_transactional_and_legacy_can_be_restored() {
    use nova3d::gpu_backend::GpuBackend;
    let (scene, camera) = scene();
    let gpu = GpuBackend::new(128, 96).unwrap();
    let legacy = synthetic(1, 0.);
    gpu.set_shadow_map(
        &legacy.depth,
        legacy.width,
        legacy.height,
        legacy.light_vp,
        legacy.bias,
        legacy.pcf,
        0.4,
    );
    let render = || {
        gpu.render_with_effects(
            &scene,
            &camera,
            RetroSettings::default(),
            Default::default(),
        )
    };
    let old = render();
    gpu.set_per_light_shadows(&scene, &[synthetic(1, 0.), synthetic(2, 1.)])
        .unwrap();
    let active = render();
    let invalid = [synthetic(1, 0.), synthetic(1, 1.)];
    assert!(gpu.set_per_light_shadows(&scene, &invalid).is_err());
    let retained = render();
    assert_eq!(
        active.pixels.iter().map(|p| p.color).collect::<Vec<_>>(),
        retained.pixels.iter().map(|p| p.color).collect::<Vec<_>>()
    );
    gpu.clear_per_light_shadows();
    let restored = render();
    assert_eq!(
        old.pixels.iter().map(|p| p.color).collect::<Vec<_>>(),
        restored.pixels.iter().map(|p| p.color).collect::<Vec<_>>()
    );
    gpu.clear_shadows();
    assert!(!gpu.shadows_enabled());
}
