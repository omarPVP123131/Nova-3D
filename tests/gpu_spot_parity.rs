#![cfg(feature = "gpu")]
use nova3d::gpu_backend::GpuBackend;
use nova3d::math::Vec3;
use nova3d::primitives;
use nova3d::{Backend, Camera, Color, Light, Material, Object, Scene, SoftwareBackend, Transform};

#[test]
#[ignore = "requires wgpu adapter"]
fn spotlight_cone_and_point_lights_match_cpu_and_are_not_silent() {
    let (w, h) = (96, 72);
    let gpu = GpuBackend::new(w, h).unwrap();
    let cpu = SoftwareBackend::new(w, h);
    let mut scene = Scene::new();
    scene.background = Color::BLACK;
    scene.add_object(
        Object::new(
            primitives::plane(10., 10., 1, 1),
            Material::matte(Color::rgb(0.65, 0.65, 0.65)),
        )
        .with_transform(&Transform::default()),
    );
    let cam = Camera::new(Vec3::new(0., 6., 7.), Vec3::ZERO, 0.9, w as f32 / h as f32);
    scene.add_light(Light::ambient(Color::WHITE, 0.05));
    let baseline = gpu.render_scene(&scene, &cam);
    let mut previous_mask: Option<Vec<bool>> = None;
    for (name, light) in [
        (
            "spot_center",
            Light::spot(
                Vec3::new(0., 4., 0.),
                Vec3::new(0., -1., 0.),
                Color::WHITE,
                1.2,
                10.,
                0.20,
                0.45,
            ),
        ),
        (
            "spot_off_axis",
            Light::spot(
                Vec3::new(-2., 4., 0.),
                Vec3::new(0., -1., 0.),
                Color::WHITE,
                1.2,
                10.,
                0.20,
                0.45,
            ),
        ),
        (
            "point",
            Light::point(Vec3::new(0., 4., 0.), Color::WHITE, 1.2, 10.),
        ),
    ] {
        scene.lights.truncate(1);
        scene.add_light(light);
        let a = cpu.render_scene(&scene, &cam);
        let b = gpu.render_scene(&scene, &cam);
        let total: u64 = a
            .pixels
            .iter()
            .zip(&b.pixels)
            .map(|(p, q)| {
                (0..3)
                    .map(|c| p.color[c].abs_diff(q.color[c]) as u64)
                    .sum::<u64>()
            })
            .sum();
        let mean = total as f64 / (w * h * 3) as f64;
        let mask: Vec<bool> = b
            .pixels
            .iter()
            .zip(&baseline.pixels)
            .map(|(a, b)| a.color[0].abs_diff(b.color[0]) > 10)
            .collect();
        let changed = mask.iter().filter(|x| **x).count();
        if name == "spot_off_axis" {
            assert!(
                previous_mask
                    .as_ref()
                    .unwrap()
                    .iter()
                    .zip(&mask)
                    .filter(|(a, b)| a != b)
                    .count()
                    > 100,
                "moving cone must change illuminated footprint"
            );
        }
        if name == "spot_center" {
            previous_mask = Some(mask);
        }
        eprintln!("{name} mean={mean:.4}/255 pixels_lit={changed}");
        assert!(changed > 100, "{name} did not illuminate the scene");
        assert!(mean < 2., "{name} differs from CPU: {mean}");
    }
}
