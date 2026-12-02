//! Performance budget tests: generous floors that catch catastrophic
//! regressions without being flaky. Heavy micro-benchmarks are `#[ignore]`.

use nova3d::ecs::World;
use nova3d::showcase::showcase_scene;
use nova3d::Renderer;
use std::time::Instant;

#[derive(Copy, Clone)]
struct Pos {
    x: f32,
}
#[derive(Copy, Clone)]
struct Vel {
    x: f32,
}

#[test]
fn ecs_throughput_floor() {
    let mut w = World::new();
    const N: usize = 50_000;
    const TICKS: usize = 200;
    for i in 0..N {
        let f = i as f32 * 0.001;
        w.spawn((Pos { x: f }, Vel { x: 1.0 }));
    }
    let t = Instant::now();
    for _ in 0..TICKS {
        w.for_each2_mut::<Pos, Vel>(|_, p, v| {
            p.x += v.x;
        });
    }
    let elapsed = t.elapsed().as_secs_f64();
    let ops = (N as f64) * (TICKS as f64) / elapsed;
    println!("ecs throughput: {ops:.0} entity-updates/sec ({elapsed:.3}s)");
    // Very generous floor: avoids CI flakiness, still catches a 100x regression.
    assert!(ops > 5e6, "ECS throughput collapsed to {ops:.0}/s");
}

#[test]
fn render_small_frame_under_budget() {
    let (scene, camera) = showcase_scene(4.0 / 3.0);
    let renderer = Renderer::new(320, 240);
    let t = Instant::now();
    let fb = renderer.render(&scene, &camera);
    let ms = t.elapsed().as_secs_f64() * 1000.0;
    println!("render 320x240 showcase: {ms:.1} ms");
    assert_eq!((fb.width, fb.height), (320, 240));
    assert!(ms < 2000.0, "small-frame render too slow: {ms:.0} ms");
}

#[test]
#[ignore]
fn bench_render_720p() {
    let (scene, camera) = showcase_scene(16.0 / 9.0);
    let renderer = Renderer::new(1280, 720);
    let t = Instant::now();
    renderer.render(&scene, &camera);
    println!(
        "render 1280x720 showcase: {:.1} ms",
        t.elapsed().as_secs_f64() * 1000.0
    );
}

#[test]
#[ignore]
fn bench_ecs_half_million() {
    let mut w = World::new();
    for i in 0..500_000 {
        let f = i as f32 * 0.001;
        w.spawn((Pos { x: f }, Vel { x: 1.0 }));
    }
    let t = Instant::now();
    for _ in 0..100 {
        w.for_each2_mut::<Pos, Vel>(|_, p, v| {
            p.x += v.x;
        });
    }
    let ops = (500_000.0 * 100.0) / t.elapsed().as_secs_f64();
    println!("ecs 500k x 100 ticks: {ops:.0} updates/sec");
}
