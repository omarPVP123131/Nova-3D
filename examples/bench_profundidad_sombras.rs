//! Paired CPU depth-map microbenchmark; no GPU and no final shading.
mod shadow_shared;
fn main() {
    let size: u32 = std::env::args()
        .nth(1)
        .expect("256 or 512")
        .parse()
        .unwrap();
    assert!(size == 256 || size == 512);
    for i in 0..32 {
        let frame = i % 24;
        let (mut scene, _) = shadow_shared::scene();
        let camera = shadow_shared::light_camera(&mut scene, -1.1 + 2.2 * frame as f32 / 23.);
        let t = std::time::Instant::now();
        let map = shadow_shared::cpu_shadow(&scene, &camera, size);
        let ms = t.elapsed().as_secs_f64() * 1000.;
        std::hint::black_box(map);
        if i >= 8 {
            println!("{frame},{ms:.6}");
        }
    }
}
