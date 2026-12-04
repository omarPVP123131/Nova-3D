//! Microbenchmark of the two *offline models*, not production render FPS.
#[path = "shadow_shared/mod.rs"]
mod fixture;
#[path = "cobertura_experimental/mod.rs"]
mod model;
use nova3d::{math::Vec3, Transform};
use std::time::Instant;
fn run(quant: bool) -> (f64, usize) {
    let start = Instant::now();
    let mut hits = 0usize;
    for frame in [0, 8, 10, 23] {
        let (mut s, c) = fixture::scene();
        s.objects[1].transform = Transform::at(Vec3::new(-1.5 + 3. * frame as f32 / 23., 1.25, 0.))
            .with_scale(Vec3::new(1.8, 2.5, 1.8))
            .to_matrix();
        let mut tris = Vec::new();
        for (i, o) in s.objects.iter().enumerate() {
            tris.extend(model::project_object(o, &c, 320, 240, i, quant));
        }
        for y in 0..240 {
            for x in 0..320 {
                hits += usize::from(model::winner(&tris, x, y).is_some());
            }
        }
    }
    (
        start.elapsed().as_secs_f64() * 1000.,
        std::hint::black_box(hits),
    )
}
fn main() {
    let (a, _) = run(false);
    let (b, _) = run(true);
    eprintln!("warmup continuous_ms={a:.3} quantized_ms={b:.3}");
    println!("pair,model,milliseconds,hit_count");
    for i in 0..5 {
        let order = if i % 2 == 0 {
            [false, true]
        } else {
            [true, false]
        };
        for q in order {
            let (ms, n) = run(q);
            println!("{i},{},{ms:.3},{n}", if q { "q256" } else { "continuous" });
        }
    }
}
