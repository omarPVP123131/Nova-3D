use nova3d::fog::{apply_fog, view_distance, FogSettings};
use nova3d::math::Vec3;
use nova3d::retro_style::RetroSettings;
use nova3d::{Backend, Camera, Color, Framebuffer, SoftwareBackend};

fn camera() -> Camera {
    let mut c = Camera::new(Vec3::new(0., 0., 5.), Vec3::ZERO, 1., 1.);
    c.near = 1.;
    c.far = 11.;
    c
}
fn cfg() -> FogSettings {
    FogSettings {
        enabled: true,
        color: Color::rgb(1., 0., 0.),
        start: 2.,
        end: 8.,
        opacity: 0.5,
    }
}
fn depth(d: f32, c: &Camera) -> f32 {
    c.far * (d - c.near) / (d * (c.far - c.near))
}
#[test]
fn perspective_and_ortho_distance_and_blend() {
    let c = camera();
    let mut f = Framebuffer::new_cleared(5, 1, Color::rgb(0., 0., 1.));
    for (i, d) in [1., 2., 5., 8.].iter().enumerate() {
        f.pixels[i].depth = depth(*d, &c);
        assert!((view_distance(f.pixels[i].depth, &c) - d).abs() < 1e-5);
    }
    apply_fog(&mut f, &c, cfg());
    assert_eq!(
        f.pixels.iter().map(|p| p.color).collect::<Vec<_>>(),
        vec![
            [0, 0, 255, 255],
            [0, 0, 255, 255],
            [64, 0, 191, 255],
            [128, 0, 128, 255],
            [0, 0, 255, 255]
        ]
    );
    let mut o = c.clone();
    o.ortho = Some((-1., 1., -1., 1.));
    assert!((view_distance(0.4, &o) - 5.).abs() < 1e-5);
    let mut f = Framebuffer::new_cleared(1, 1, Color::BLUE);
    f.pixels[0].depth = 0.4;
    f.pixels[0].color[3] = 31;
    apply_fog(&mut f, &o, cfg());
    assert_eq!(f.pixels[0].color, [64, 0, 191, 31]);
    assert_eq!(f.pixels[0].depth, 0.4);
}
#[test]
fn invalid_and_disabled_are_noops_and_opacity_is_clamped() {
    let c = camera();
    let mut f = Framebuffer::new_cleared(1, 1, Color::BLUE);
    f.pixels[0].depth = depth(8., &c);
    for invalid in [
        FogSettings::default(),
        FogSettings { end: 2., ..cfg() },
        FogSettings {
            start: f32::NAN,
            ..cfg()
        },
        FogSettings {
            opacity: f32::INFINITY,
            ..cfg()
        },
        FogSettings {
            color: Color::rgb(f32::NAN, 0., 0.),
            ..cfg()
        },
    ] {
        apply_fog(&mut f, &c, invalid);
        assert_eq!(f.pixels[0].color, [0, 0, 255, 255]);
    }
    apply_fog(
        &mut f,
        &c,
        FogSettings {
            opacity: 2.,
            ..cfg()
        },
    );
    assert_eq!(f.pixels[0].color, [255, 0, 0, 255]);
}
#[test]
fn fog_disabled_preserves_previous_renderer_and_msaa_resolve() {
    let (scene, camera) = nova3d::showcase::showcase_scene(1.);
    let mut cpu = SoftwareBackend::new(48, 48);
    for msaa in [1, 2] {
        cpu.msaa = msaa;
        let old = cpu.render_scene_with_retro(&scene, &camera, RetroSettings::classic());
        let new = cpu.render_scene_with_effects(
            &scene,
            &camera,
            RetroSettings::classic(),
            FogSettings::default(),
        );
        assert_eq!(old.hash(), new.hash());
        let fog = cpu.render_scene_with_effects(
            &scene,
            &camera,
            RetroSettings::default(),
            FogSettings {
                start: 1.,
                end: 12.,
                ..cfg()
            },
        );
        assert_ne!(fog.hash(), cpu.render_scene(&scene, &camera).hash());
    }
}
