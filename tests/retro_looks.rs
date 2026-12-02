use nova3d::retro_style::{apply_color_look, RetroLook};
use nova3d::{Backend, Color, Framebuffer, SoftwareBackend};
#[test]
fn no_snap_matches_regular_render() {
    let (scene, camera) = nova3d::showcase::showcase_scene(4.0 / 3.0);
    let gpu = SoftwareBackend::new(96, 72);
    assert_eq!(
        gpu.render_scene(&scene, &camera).hash(),
        gpu.render_scene_with_vertex_snap(&scene, &camera, 0.0)
            .hash()
    );
    assert_eq!(
        gpu.render_scene(&scene, &camera).hash(),
        gpu.render_scene_with_vertex_snap(&scene, &camera, f32::NAN)
            .hash()
    );
    assert_eq!(
        gpu.render_scene(&scene, &camera).hash(),
        gpu.render_scene_with_vertex_snap(&scene, &camera, f32::MIN_POSITIVE)
            .hash()
    );
    assert_ne!(
        gpu.render_scene(&scene, &camera).hash(),
        gpu.render_scene_with_vertex_snap(&scene, &camera, 2.0)
            .hash()
    );
}
#[test]
fn color_modes_are_repeatable_and_preserve_alpha_and_depth() {
    let mut a = Framebuffer::new_cleared(8, 8, Color::new(0.3, 0.4, 0.5, 0.3));
    a.pixels[0].depth = 0.25;
    let mut b = Framebuffer::new_cleared(8, 8, Color::new(0.3, 0.4, 0.5, 0.3));
    b.pixels[0].depth = 0.25;
    let clean = a.hash();
    apply_color_look(&mut a, RetroLook::Clean);
    assert_eq!(a.hash(), clean);
    apply_color_look(&mut a, RetroLook::Classic);
    apply_color_look(&mut b, RetroLook::Classic);
    assert_eq!(a.hash(), b.hash());
    assert_ne!(a.hash(), clean);
    assert_eq!(a.pixels[0].depth, 0.25);
    assert_eq!(a.pixels[0].color[3], 77);
}
