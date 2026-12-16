use nova3d::retro_style::{apply_color_look, apply_color_settings, RetroLook, RetroSettings};
use nova3d::{Backend, Color, Framebuffer, SoftwareBackend};

#[test]
fn defaults_are_safe_and_invalid_values_disable_effects() {
    assert_eq!(
        RetroSettings::default().normalized(),
        RetroSettings::default()
    );
    assert_eq!(RetroSettings::classic().vertex_snap, 0.0);
    for snap in [f32::NAN, f32::INFINITY, -1.0, 0.001, 65.0] {
        assert_eq!(
            RetroSettings {
                vertex_snap: snap,
                color_bits: 99,
                dither: true
            }
            .normalized(),
            RetroSettings::default()
        );
    }
    assert_eq!(
        RetroSettings {
            vertex_snap: 0.5,
            color_bits: 8,
            dither: true
        }
        .normalized(),
        RetroSettings {
            vertex_snap: 0.5,
            color_bits: 0,
            dither: false
        }
    );
}

#[test]
fn classic_color_is_backwards_compatible_and_preserves_alpha_depth() {
    let mut old = Framebuffer::new_cleared(20, 20, Color::new(0.3, 0.4, 0.5, 0.3));
    old.pixels[3].depth = 0.2;
    let mut new = Framebuffer::new_cleared(20, 20, Color::new(0.3, 0.4, 0.5, 0.3));
    new.pixels[3].depth = 0.2;
    apply_color_look(&mut old, RetroLook::Classic);
    apply_color_settings(&mut new, RetroSettings::classic());
    assert_eq!(old.hash(), new.hash());
    assert_eq!(new.pixels[3].depth, 0.2);
    assert_eq!(new.pixels[3].color[3], 77);
    for bits in 1..=7 {
        let mut frame = Framebuffer::new_cleared(8, 8, Color::new(0.31, 0.49, 0.71, 1.0));
        apply_color_settings(
            &mut frame,
            RetroSettings {
                vertex_snap: 0.0,
                color_bits: bits,
                dither: false,
            },
        );
        assert!(frame
            .pixels
            .iter()
            .all(|p| p.color == frame.pixels[0].color));
    }
}

#[test]
fn shared_cpu_render_default_matches_normal_and_options_change_output() {
    let (scene, camera) = nova3d::showcase::showcase_scene(4.0 / 3.0);
    let cpu = SoftwareBackend::new(96, 72);
    let normal = cpu.render_scene(&scene, &camera);
    let clean = cpu.render_scene_with_retro(&scene, &camera, RetroSettings::default());
    assert_eq!(normal.hash(), clean.hash());
    let retro = cpu.render_scene_with_retro(
        &scene,
        &camera,
        RetroSettings {
            vertex_snap: 2.0,
            ..RetroSettings::classic()
        },
    );
    assert_ne!(normal.hash(), retro.hash());
}
