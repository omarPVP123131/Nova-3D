//! Coverage in the safe interior of a two-triangle quad crossing the left
//! frustum plane. Counts are observations, not universal parity assertions.
use nova3d::math::{Vec2, Vec3};
use nova3d::mesh::{Mesh, Vertex};
use nova3d::{fog::FogSettings, retro_style::RetroSettings};
use nova3d::{Camera, Color, Framebuffer, Light, Material, Object, Scene, SoftwareBackend};
fn fixture(off: f32) -> (Camera, [Scene; 2]) {
    const W: f32 = 97.;
    const H: f32 = 73.;
    let mut cam = Camera::new(
        Vec3::ZERO,
        Vec3::new(0., 0., -1.),
        std::f32::consts::FRAC_PI_2,
        W / H,
    );
    cam.near = 0.5;
    cam.far = 30.;
    let p = [(-8.5, 10.5), (54.5, 14.5), (50.5, 50.5), (-4.5, 55.5)]
        .map(|(x, y)| (x * W / 64. + off, y * H / 64.));
    let build = |indices: [usize; 3]| {
        let v = indices.map(|i| {
            let (x, y) = p[i];
            let d = 4.;
            Vertex::new(
                Vec3::new((2. * x / W - 1.) * d * W / H, (1. - 2. * y / H) * d, -d),
                Vec3::new(0., 0., 1.),
                Vec2::ZERO,
            )
        });
        let mut s = Scene::new();
        s.background = Color::BLACK;
        s.add_light(Light::ambient(Color::WHITE, 1.));
        s.objects = vec![Object::new(
            Mesh::new(v.to_vec(), vec![0, 1, 2]),
            Material::matte(Color::WHITE),
        )];
        s
    };
    (cam, [build([0, 1, 2]), build([0, 2, 3])])
}
fn verify(a: &Framebuffer, b: &Framebuffer) {
    let mut overlap = 0;
    for y in 22..45 {
        for x in 2..55 {
            let i = (y * 97 + x) as usize;
            let c = a.pixels[i].depth < 1.;
            let d = b.pixels[i].depth < 1.;
            assert!(c || d, "gap in safe interior {x},{y}");
            overlap += usize::from(c && d);
        }
    }
    eprintln!("shared masks overlap in safe interior: {overlap}");
}
#[test]
fn cpu_perspective_clipped_pair_has_no_interior_gap() {
    let cpu = SoftwareBackend::new(97, 73);
    for off in [-1. / 1024., 0., 1. / 1024., 1. / 256.] {
        let (cam, [a, b]) = fixture(off);
        verify(
            &cpu.render_scene_with_effects(
                &a,
                &cam,
                RetroSettings::default(),
                FogSettings::default(),
            ),
            &cpu.render_scene_with_effects(
                &b,
                &cam,
                RetroSettings::default(),
                FogSettings::default(),
            ),
        );
    }
}
#[cfg(feature = "gpu")]
#[test]
#[ignore = "requires wgpu adapter; no general parity guarantee"]
fn gpu_perspective_clipped_pair_has_no_interior_gap() {
    let gpu = nova3d::gpu_backend::GpuBackend::new(97, 73).unwrap();
    eprintln!("adapter={}", gpu.adapter_info);
    for off in [-1. / 1024., 0., 1. / 1024., 1. / 256.] {
        let (cam, [a, b]) = fixture(off);
        verify(
            &gpu.render_effects_with_depth(
                &a,
                &cam,
                RetroSettings::default(),
                FogSettings::default(),
            )
            .unwrap(),
            &gpu.render_effects_with_depth(
                &b,
                &cam,
                RetroSettings::default(),
                FogSettings::default(),
            )
            .unwrap(),
        );
    }
}
