//! Deterministic shared fixture for tests, visualization and local benchmarks.
#![allow(dead_code)]
use nova3d::math::{radians, Vec3};
use nova3d::primitives;
use nova3d::{
    Backend, Camera, Color, Light, Material, Object, RenderMode, Scene, SoftwareBackend, Transform,
};

pub const MAP: u32 = 256;
pub const BIAS: f32 = 0.003;
pub const PCF: u32 = 3;
pub const DARKNESS: f32 = 0.85;
pub fn scene() -> (Scene, Camera) {
    let mut s = Scene::new();
    s.background = Color::rgb(0.13, 0.16, 0.17);
    s.add_object(
        Object::new(
            primitives::plane(20., 20., 1, 1),
            Material::matte(Color::rgb(0.49, 0.48, 0.43)),
        )
        .with_transform(&Transform::default()),
    );
    s.add_object(
        Object::new(
            primitives::cube(1.),
            Material::matte(Color::rgb(0.36, 0.42, 0.41)),
        )
        .with_transform(
            &Transform::at(Vec3::new(0., 1.25, 0.)).with_scale(Vec3::new(1.8, 2.5, 1.8)),
        ),
    );
    s.add_object(
        Object::new(
            primitives::cube(1.),
            Material::matte(Color::rgb(0.43, 0.30, 0.22)),
        )
        .with_transform(
            &Transform::at(Vec3::new(2.3, 0.5, -1.4)).with_scale(Vec3::new(1., 1., 1.)),
        ),
    );
    s.add_light(Light::ambient(Color::WHITE, 0.24));
    s.add_light(Light::point(
        Vec3::new(3., 5., 3.),
        Color::rgb(1., 0.90, 0.78),
        1.4,
        14.,
    ));
    let mut camera = Camera::new(
        Vec3::new(7., 6., 10.),
        Vec3::new(0., 0.6, 0.),
        radians(48.),
        4. / 3.,
    );
    camera.far = 100.;
    (s, camera)
}
/// The point moves in an arc; its shadow is a single perspective map, not an omnidirectional cubemap.
pub fn light_camera(s: &mut Scene, t: f32) -> Camera {
    let pos = Vec3::new(3.8 * t.sin(), 5., 3.0 + 0.8 * t.cos());
    if let Light::Point { position, .. } = &mut s.lights[1] {
        *position = pos;
    } else {
        panic!("fixture light missing");
    }
    let mut camera = Camera::new(pos, Vec3::new(0., 0., 0.), radians(110.), 1.);
    camera.near = 0.5;
    camera.far = 30.;
    camera
}
pub fn cpu_shadow(s: &Scene, c: &Camera, size: u32) -> Vec<f32> {
    let mut renderer = SoftwareBackend::new(size, size);
    renderer.mode = RenderMode::Depth;
    renderer
        .render_scene(s, c)
        .pixels
        .into_iter()
        .map(|p| p.depth)
        .collect()
}
pub fn configure_cpu(cpu: &mut SoftwareBackend, map: Vec<f32>, lc: &Camera, size: u32) {
    cpu.shadow_map = Some(map);
    cpu.shadow_width = size;
    cpu.shadow_height = size;
    cpu.shadow_vp = Some(lc.view_projection());
    cpu.shadow_bias = BIAS;
    cpu.shadow_pcf = PCF;
    cpu.shadow_darkness = DARKNESS;
}
