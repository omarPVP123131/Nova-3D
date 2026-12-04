//! Non-vacuity for PCF 5, two separate lights and combined fog/retro.
#[path = "../examples/sombras_multiples_shared/mod.rs"]
mod fixture;
use nova3d::{
    fog::FogSettings, retro_style::RetroSettings, texture::TextureQuality, SoftwareBackend,
};
fn settings() -> (FogSettings, RetroSettings, TextureQuality) {
    (
        fixture::fog(),
        RetroSettings::classic(),
        TextureQuality {
            mipmaps: true,
            anisotropic_4x: false,
        },
    )
}
fn scene() -> (
    nova3d::Scene,
    nova3d::Camera,
    Vec<nova3d::light_shadows::LightShadow>,
) {
    let (mut s, c) = fixture::scene();
    let mut maps = fixture::maps(&mut s, 0.4);
    for m in &mut maps {
        m.pcf = 5;
        assert!(m.depth.iter().filter(|&&x| x < 1.).count() > 200);
    }
    assert_eq!(maps.len(), 2);
    (s, c, maps)
}
fn changed(a: &nova3d::Framebuffer, b: &nova3d::Framebuffer) -> usize {
    a.pixels
        .iter()
        .zip(&b.pixels)
        .filter(|(a, b)| (0..3).any(|k| a.color[k].abs_diff(b.color[k]) > 5))
        .count()
}
#[test]
fn cpu_two_shadow_maps_pcf5_change_combined_fog_retro_frame() {
    let (s, c, m) = scene();
    let cpu = SoftwareBackend::new(192, 144);
    let (fog, retro, q) = settings();
    let on = cpu
        .render_scene_with_light_shadows(&s, &c, retro, fog, q, &m)
        .unwrap();
    let off = cpu
        .render_scene_with_light_shadows(&s, &c, retro, fog, q, &[])
        .unwrap();
    assert!(changed(&on, &off) > 20);
}
#[cfg(feature = "gpu")]
#[test]
#[ignore = "requires a wgpu adapter; no physical GPU parity claim"]
fn gpu_two_shadow_maps_pcf5_change_combined_fog_retro_frame() {
    let (s, c, m) = scene();
    let gpu = nova3d::gpu_backend::GpuBackend::new(192, 144).unwrap();
    eprintln!("adapter={}", gpu.adapter_info);
    let (fog, retro, q) = settings();
    gpu.set_texture_quality(q);
    let specs: Vec<_> = m.iter().map(|x| x.spec()).collect();
    gpu.render_per_light_shadow_maps_on_gpu(&s, &specs).unwrap();
    let on = gpu.render_effects_with_depth(&s, &c, retro, fog).unwrap();
    gpu.clear_shadows();
    let off = gpu.render_effects_with_depth(&s, &c, retro, fog).unwrap();
    assert!(changed(&on, &off) > 20);
}
