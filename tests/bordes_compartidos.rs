//! Regression for a controlled orthographic quad: no interior coverage holes.
//! Counts of overlapping triangles and order-sensitive pixels are diagnostic,
//! not asserted as a permanent CPU implementation contract.
use nova3d::fog::FogSettings;
use nova3d::math::{Vec2, Vec3};
use nova3d::mesh::{Mesh, Vertex};
use nova3d::retro_style::RetroSettings;
use nova3d::{Camera, Color, Framebuffer, Light, Material, Object, Scene, SoftwareBackend};
fn camera() -> Camera {
    Camera::orthographic(Vec3::new(0., 0., 10.), Vec3::ZERO, 32., 32., 0.1, 100.)
}
fn objects(dx: f32) -> [Object; 2] {
    let points = [
        (12.5 + dx, 12.5),
        (51.5 + dx, 12.5),
        (51.5 + dx, 51.5),
        (12.5 + dx, 51.5),
    ];
    let make = |ix: [usize; 3], color| {
        let v = ix.map(|i| {
            let (x, y) = points[i];
            Vertex::new(
                Vec3::new(x - 32., 32. - y, 0.),
                Vec3::new(0., 0., 1.),
                Vec2::ZERO,
            )
        });
        Object::new(Mesh::new(v.to_vec(), vec![0, 1, 2]), Material::matte(color))
    };
    [make([0, 1, 2], Color::RED), make([0, 2, 3], Color::BLUE)]
}
fn scene(objects: Vec<Object>) -> Scene {
    let mut s = Scene::new();
    s.background = Color::BLACK;
    s.add_light(Light::ambient(Color::WHITE, 1.));
    s.objects = objects;
    s
}
fn inspect(a: &Framebuffer, b: &Framebuffer, ab: &Framebuffer, ba: &Framebuffer) {
    let mut overlap = 0;
    let mut order = 0;
    // Strictly inside the quad for every tested displacement. An edge pixel
    // on the outer perimeter is intentionally not called an interior crack.
    for y in 14..50 {
        for x in 14..50 {
            let i = (y * 64 + x) as usize;
            let (a, b) = (a.pixels[i].depth < 1., b.pixels[i].depth < 1.);
            assert!(a || b, "uncovered interior ({x},{y})");
            assert!(ab.pixels[i].depth < 1. && ba.pixels[i].depth < 1.);
            overlap += usize::from(a && b);
            order += usize::from(ab.pixels[i].color != ba.pixels[i].color);
        }
    }
    eprintln!("interior overlap={overlap} color order-sensitive={order}");
}
#[test]
fn cpu_two_triangles_cover_interior_at_small_subpixel_shifts() {
    let backend = SoftwareBackend::new(64, 64);
    let cam = camera();
    for dx in [0., 1. / 65536., 1. / 1024., -1. / 65536., -1. / 1024.] {
        let [a, b] = objects(dx);
        let render = |s: &Scene| {
            backend.render_scene_with_effects(
                s,
                &cam,
                RetroSettings::default(),
                FogSettings::default(),
            )
        };
        inspect(
            &render(&scene(vec![a.clone()])),
            &render(&scene(vec![b.clone()])),
            &render(&scene(vec![a.clone(), b.clone()])),
            &render(&scene(vec![b, a])),
        );
    }
}
#[cfg(feature = "gpu")]
#[test]
#[ignore = "requires wgpu adapter; not a universal parity test"]
fn gpu_two_triangles_cover_interior_at_small_subpixel_shifts() {
    use nova3d::gpu_backend::GpuBackend;
    let backend = GpuBackend::new(64, 64).expect("wgpu adapter");
    let cam = camera();
    eprintln!("adapter={}", backend.adapter_info);
    for dx in [0., 1. / 65536., 1. / 1024., -1. / 65536., -1. / 1024.] {
        let [a, b] = objects(dx);
        let render = |s: &Scene| {
            backend
                .render_effects_with_depth(
                    s,
                    &cam,
                    RetroSettings::default(),
                    FogSettings::default(),
                )
                .expect("real GPU depth readback")
        };
        inspect(
            &render(&scene(vec![a.clone()])),
            &render(&scene(vec![b.clone()])),
            &render(&scene(vec![a.clone(), b.clone()])),
            &render(&scene(vec![b, a])),
        );
    }
}
