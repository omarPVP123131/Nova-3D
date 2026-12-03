//! Regression for clearly separated tilted surfaces, not an equality guarantee.
use nova3d::math::{Vec2, Vec3};
use nova3d::mesh::{Mesh, Vertex};
use nova3d::{Backend, Camera, Color, Light, Material, Object, Scene, SoftwareBackend};

fn object(points: [(f32, f32); 3], color: Color, dx: f32, offset: f32) -> Object {
    let vertices = points.map(|(x, y)| {
        let x = x + dx;
        Vertex::new(
            Vec3::new(x, y, 0.3 * x + 0.18 * y + offset),
            Vec3::new(-0.3, -0.18, 1.0).normalize(),
            Vec2::ZERO,
        )
    });
    Object::new(
        Mesh::new(vertices.to_vec(), vec![0, 1, 2]),
        Material::matte(color),
    )
}
fn setup(i: usize, offset: f32) -> (Scene, Camera) {
    let mut scene = Scene::new();
    scene.add_light(Light::ambient(Color::WHITE, 1.));
    let red = object([(-2.1, -1.6), (2.2, -1.2), (-1.8, 1.7)], Color::RED, 0., 0.);
    let blue = object(
        [(-1.8, -1.4), (2.1, -1.), (-1.45, 1.6)],
        Color::BLUE,
        -0.35 + i as f32 * 0.7 / 7.,
        offset,
    );
    scene.objects = vec![red, blue];
    let camera = Camera::new(
        Vec3::new(0., 0., 6.),
        Vec3::ZERO,
        50f32.to_radians(),
        320. / 240.,
    );
    (scene, camera)
}
#[test]
fn cpu_moving_inclined_separated_planes_keep_near_surface_and_order() {
    let cpu = SoftwareBackend::new(320, 240);
    for offset in [0.01, 0.001] {
        for i in 0..8 {
            let (mut scene, camera) = setup(i, offset);
            let first = cpu.render_scene(&scene, &camera);
            scene.objects.reverse();
            let reversed = cpu.render_scene(&scene, &camera);
            assert_eq!(first.hash(), reversed.hash(), "offset={offset}, frame={i}");
            let original = scene.objects.clone();
            scene.objects = vec![original[1].clone()];
            let red = cpu.render_scene(&scene, &camera);
            scene.objects = vec![original[0].clone()];
            let blue = cpu.render_scene(&scene, &camera);
            let mut overlap = 0usize;
            for ((r, b), result) in red.pixels.iter().zip(&blue.pixels).zip(&first.pixels) {
                if r.depth < 1.0 && b.depth < 1.0 {
                    overlap += 1;
                    assert!(
                        result.color[2] > 200,
                        "near plane must win offset={offset} frame={i}"
                    );
                }
            }
            assert!(overlap > 5000, "insufficient overlap: {overlap}");
        }
    }
}
#[cfg(feature = "gpu")]
#[test]
#[ignore = "requires wgpu adapter"]
fn gpu_moving_inclined_separated_planes_match_order_and_cpu_with_edge_tolerance() {
    use nova3d::gpu_backend::GpuBackend;
    let cpu = SoftwareBackend::new(320, 240);
    let gpu = GpuBackend::new(320, 240).expect("wgpu adapter required");
    eprintln!("adapter: {}", gpu.adapter_info);
    for offset in [0.01, 0.001] {
        for i in 0..8 {
            let (mut scene, camera) = setup(i, offset);
            let a = cpu.render_scene(&scene, &camera);
            let b = gpu.render_scene(&scene, &camera);
            scene.objects.reverse();
            let ar = cpu.render_scene(&scene, &camera);
            let br = gpu.render_scene(&scene, &camera);
            assert_eq!(a.hash(), ar.hash(), "CPU order offset={offset} frame={i}");
            assert_eq!(b.hash(), br.hash(), "GPU order offset={offset} frame={i}");
            let mut count = 0usize;
            let mut sum = 0u64;
            for (x, y) in a.pixels.iter().zip(&b.pixels) {
                let ds = [
                    x.color[0].abs_diff(y.color[0]),
                    x.color[1].abs_diff(y.color[1]),
                    x.color[2].abs_diff(y.color[2]),
                ];
                count += usize::from(*ds.iter().max().unwrap() > 24);
                sum += ds.iter().map(|&v| u64::from(v)).sum::<u64>();
            }
            let mean = sum as f64 / (320. * 240. * 3.);
            assert!(
                count < 30 && mean < 0.05,
                "offset={offset} frame={i} high={count} mean={mean}"
            );
        }
    }
}
