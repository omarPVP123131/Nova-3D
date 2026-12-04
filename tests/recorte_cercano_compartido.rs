//! Controlled planar quad crossing the near plane. Interior only, not parity.
#[path = "../examples/recorte_subpixel/mod.rs"]
mod fixtures;
use fixtures::*;
use nova3d::{fog::FogSettings, retro_style::RetroSettings, Framebuffer, SoftwareBackend};
fn check(a: &Framebuffer, b: &Framebuffer, left: f32, right: f32, off: f32) {
    let mut count = 0;
    for y in 0..H as usize {
        for x in 0..W as usize {
            if safe(x, y, left, right, off) {
                count += 1;
                let i = y * W as usize + x;
                assert!(
                    a.pixels[i].depth < 1. || b.pixels[i].depth < 1.,
                    "gap ({x},{y}) near pair {left}/{right} offset={off}"
                );
            }
        }
    }
    assert!(count > 100);
}
fn fixtures_for_render(mut render: impl FnMut(&nova3d::Scene) -> Framebuffer) {
    for (l, r) in [(0.3, 2.), (2., 0.3), (0.49, 0.51), (0.2, 3.)] {
        for off in [-1. / 256., -1. / 1024., 0., 1. / 1024., 1. / 256.] {
            for diag in [false, true] {
                for reverse in [false, true] {
                    let [a, b] = pair(l, r, off, diag, reverse);
                    check(
                        &render(&scene(vec![a])),
                        &render(&scene(vec![b])),
                        l,
                        r,
                        off,
                    );
                }
            }
        }
    }
}
#[test]
fn cpu_near_clipped_shared_quad_has_no_safe_interior_gaps() {
    let cpu = SoftwareBackend::new(W, H);
    let cam = camera();
    fixtures_for_render(|s| {
        cpu.render_scene_with_effects(s, &cam, RetroSettings::default(), FogSettings::default())
    });
}
#[cfg(feature = "gpu")]
#[test]
#[ignore = "requires a GPU adapter; limited fixture, not a general parity test"]
fn gpu_near_clipped_shared_quad_has_no_safe_interior_gaps() {
    let gpu = nova3d::gpu_backend::GpuBackend::new(W, H).unwrap();
    let cam = camera();
    eprintln!("adapter={}", gpu.adapter_info);
    fixtures_for_render(|s| {
        gpu.render_effects_with_depth(s, &cam, RetroSettings::default(), FogSettings::default())
            .unwrap()
    });
}

#[test]
fn cpu_two_pixel_triangle_reaches_center_for_both_windings() {
    let cpu = SoftwareBackend::new(W, H);
    let cam = camera();
    for reverse in [false, true] {
        for off in [-1. / 256., 0., 1. / 256.] {
            let f = cpu.render_scene_with_effects(
                &scene(vec![tiny(2., off, reverse)]),
                &cam,
                RetroSettings::default(),
                FogSettings::default(),
            );
            assert!(f.pixels[36 * W as usize + 48].depth < 1.);
        }
    }
}
#[cfg(feature = "gpu")]
#[test]
#[ignore = "requires a GPU adapter"]
fn gpu_two_pixel_triangle_reaches_center_for_both_windings() {
    let gpu = nova3d::gpu_backend::GpuBackend::new(W, H).unwrap();
    let cam = camera();
    eprintln!("adapter={}", gpu.adapter_info);
    for reverse in [false, true] {
        for off in [-1. / 256., 0., 1. / 256.] {
            let f = gpu
                .render_effects_with_depth(
                    &scene(vec![tiny(2., off, reverse)]),
                    &cam,
                    RetroSettings::default(),
                    FogSettings::default(),
                )
                .unwrap();
            assert!(f.pixels[36 * W as usize + 48].depth < 1.);
        }
    }
}
