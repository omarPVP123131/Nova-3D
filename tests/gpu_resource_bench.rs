//! Repeatable, ignored offscreen microbenchmark; no FPS claim about hardware.
#![cfg(feature = "gpu")]
use nova3d::gpu_backend::GpuBackend;
use nova3d::math::Vec3;
use nova3d::{
    primitives, Backend, Camera, Color, Light, Material, Object, Scene, Texture, Transform,
};
use std::time::Instant;
fn run(shared: bool) {
    let gpu = GpuBackend::new(64, 64).expect("no usable wgpu adapter");
    if std::env::var("NOVA_BENCH_MIPS").as_deref() == Ok("1") {
        gpu.set_mipmaps_enabled(true);
    }
    let mut scene = Scene::new();
    scene.add_light(Light::ambient(Color::WHITE, 1.0));
    let base = Texture::solid(Color::RED, 512, 512);
    for i in 0..16 {
        let tex = if shared {
            base.clone()
        } else {
            Texture::solid(Color::rgb(i as f32 / 16.0, 0.2, 0.8), 512, 512)
        };
        scene.add_object(
            Object::new(primitives::cube(0.2), Material::textured(tex))
                .with_transform(&Transform::at(Vec3::new((i as f32 - 8.0) * 0.25, 0.0, 0.0))),
        );
    }
    let camera = Camera::new(
        Vec3::new(0.0, 0.0, 5.0),
        Vec3::ZERO,
        60f32.to_radians(),
        1.0,
    );
    let start = Instant::now();
    std::hint::black_box(gpu.render_scene(&scene, &camera));
    let first = start.elapsed().as_secs_f64() * 1000.0;
    let mut times = Vec::new();
    for _ in 0..25 {
        let t = Instant::now();
        std::hint::black_box(gpu.render_scene(&scene, &camera));
        times.push(t.elapsed().as_secs_f64() * 1000.0);
    }
    times.sort_by(|a, b| a.total_cmp(b));
    println!("case={} mipmaps={} adapter={} first_ms={first:.3} median_ms={:.3} p90_ms={:.3} cached_bindings={} draws={}",if shared {"cloned"} else {"distinct"},gpu.mipmaps_enabled(),gpu.adapter_info,times[12],times[22],gpu.texture_cache_count(),gpu.draw_calls());
}
#[test]
#[ignore = "benchmark requires wgpu adapter; results are environment-specific"]
fn measure() {
    match std::env::var("NOVA_BENCH_CASE").as_deref() {
        Ok("cloned") => run(true),
        Ok("distinct") => run(false),
        _ => {
            run(true);
            run(false);
        }
    }
}
