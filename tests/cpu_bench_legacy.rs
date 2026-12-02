//! Reproducible local CPU baseline, not a target-PC benchmark.
use nova3d::math::Vec3;
use nova3d::{
    primitives, Backend, Camera, Color, Light, Material, Object, Scene, SoftwareBackend, Transform,
};
use std::time::Instant;

#[test]
#[ignore = "manual CPU timing"]
fn cpu_scenes() {
    for kind in ["showcase", "showcase_gouraud", "geometry"] {
        let (scene, camera) = if kind.starts_with("showcase") {
            let (mut scene, camera) = nova3d::showcase::showcase_scene(4.0 / 3.0);
            if kind == "showcase_gouraud" {
                for obj in &mut scene.objects {
                    obj.material.shade_mode = nova3d::ShadeMode::Gouraud;
                }
            }
            (scene, camera)
        } else {
            let mut scene = Scene::new();
            scene.add_light(Light::ambient(Color::WHITE, 1.0));
            let mesh = primitives::sphere(0.18, 20, 12);
            for y in 0..6 {
                for x in 0..8 {
                    scene.add_object(
                        Object::new(mesh.clone(), Material::matte(Color::rgb(0.4, 0.7, 0.9)))
                            .with_transform(&Transform::at(Vec3::new(
                                (x as f32 - 3.5) * 0.48,
                                (y as f32 - 2.5) * 0.48,
                                0.0,
                            ))),
                    );
                }
            }
            (
                scene,
                Camera::new(
                    Vec3::new(0.0, 0.0, 5.0),
                    Vec3::ZERO,
                    60f32.to_radians(),
                    4.0 / 3.0,
                ),
            )
        };
        let renderer = SoftwareBackend::new(320, 240);
        let warm = renderer.render_scene(&scene, &camera);
        let hash = warm.hash();
        let mut times = Vec::new();
        for _ in 0..15 {
            let t = Instant::now();
            let frame = renderer.render_scene(&scene, &camera);
            times.push(t.elapsed().as_secs_f64() * 1000.0);
            assert_eq!(frame.hash(), hash);
        }
        times.sort_by(|a, b| a.total_cmp(b));
        println!(
            "scene={kind} size=320x240 median_ms={:.3} p90_ms={:.3} hash={hash:016x} threads={}",
            times[7],
            times[13],
            rayon::current_num_threads()
        );
    }
}
