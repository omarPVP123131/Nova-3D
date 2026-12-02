#![allow(dead_code)]
#[path = "../materiales_shared/mod.rs"]
mod materials;
use nova3d::light_shadows::{LightShadow, LightShadowSpec};
use nova3d::math::{radians, Vec3};
use nova3d::texture::FilterMode;
use nova3d::{Backend, Camera, Color, Light, RenderMode, Scene, SoftwareBackend};
pub const SIZE: u32 = 192;
pub fn scene() -> (Scene, Camera) {
    let (mut s, c) = materials::scene(FilterMode::Bilinear);
    s.lights = vec![
        Light::ambient(Color::rgb(0.8, 0.9, 1.0), 0.22),
        Light::point(
            Vec3::new(-2.5, 3.3, 3.3),
            Color::rgb(1.0, 0.68, 0.4),
            1.0,
            14.,
        ),
        Light::point(
            Vec3::new(2.5, 3.3, 3.3),
            Color::rgb(0.45, 0.7, 1.0),
            1.0,
            14.,
        ),
    ];
    (s, c)
}
fn views(s: &mut Scene, phase: f32) -> Vec<(usize, Camera)> {
    if let Light::Point { position, .. } = &mut s.lights[1] {
        position.x = -2.5 + 0.5 * phase.sin();
    }
    [1usize, 2]
        .into_iter()
        .map(|i| {
            let p = match s.lights[i] {
                Light::Point { position, .. } => position,
                _ => unreachable!(),
            };
            let mut c = Camera::new(p, Vec3::new(0., 0.5, 0.), radians(112.), 1.);
            c.near = 0.4;
            c.far = 32.;
            (i, c)
        })
        .collect()
}
pub fn specs(s: &mut Scene, phase: f32) -> Vec<LightShadowSpec> {
    views(s, phase)
        .iter()
        .map(|(i, c)| LightShadowSpec {
            light_index: *i,
            width: SIZE,
            height: SIZE,
            light_vp: c.view_projection(),
            bias: 0.004,
            pcf: 3,
            darkness: 0.9,
        })
        .collect()
}
pub fn maps(s: &mut Scene, phase: f32) -> Vec<LightShadow> {
    views(s, phase)
        .iter()
        .map(|(i, c)| {
            let mut depth = SoftwareBackend::new(SIZE, SIZE);
            depth.mode = RenderMode::Depth;
            let map = depth
                .render_scene(s, c)
                .pixels
                .iter()
                .map(|p| p.depth)
                .collect();
            LightShadow {
                light_index: *i,
                depth: map,
                width: SIZE,
                height: SIZE,
                light_vp: c.view_projection(),
                bias: 0.004,
                pcf: 3,
                darkness: 0.9,
            }
        })
        .collect()
}
pub fn fog() -> nova3d::fog::FogSettings {
    materials::fog()
}
