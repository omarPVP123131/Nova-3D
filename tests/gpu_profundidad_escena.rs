#![cfg(feature = "gpu")]
#[path = "../examples/shadow_shared/mod.rs"]
mod fixture;
use nova3d::{gpu_backend::GpuBackend, retro_style::RetroSettings, Backend, SoftwareBackend};
#[test]
#[ignore = "requires wgpu adapter"]
fn real_scene_has_depth_variation_and_agrees_with_cpu_away_from_edges() {
    let (scene, camera) = fixture::scene();
    let cpu = SoftwareBackend::new(320, 240);
    let gpu = GpuBackend::new(320, 240).unwrap();
    let a = cpu.render_scene(&scene, &camera);
    let b = gpu
        .render_depth_readback(&scene, &camera, RetroSettings::default())
        .unwrap();
    let mut common = 0;
    let mut diff = 0;
    let mut max_error = 0f32;
    let mut min = 1f32;
    let mut max = 0f32;
    for (x, y) in a.pixels.iter().zip(&b) {
        let c = x.depth < 1.;
        let d = *y < 1.;
        diff += usize::from(c != d);
        if c && d {
            common += 1;
            min = min.min(*y);
            max = max.max(*y);
            max_error = max_error.max((x.depth - y).abs());
        }
    }
    eprintln!(
        "{} common={common} mismatch={diff} depth_range={min}..{max} max_error={max_error}",
        gpu.adapter_info
    );
    assert!(common > 10000 && diff < 200 && max - min > 0.005 && max_error < 0.00005);
}
