//! Benchmark full CPU render; run prebuilt baseline and candidate alternately.
#[path = "shadow_shared/mod.rs"]
mod fixture;
use nova3d::math::Vec3;
use nova3d::{fog::FogSettings, retro_style::RetroSettings};
use nova3d::{primitives, Color, Material, Object, SoftwareBackend, Transform};
fn main() {
    let n: usize = std::env::args()
        .nth(1)
        .expect("3 or 75 objects")
        .parse()
        .unwrap();
    assert!(n == 3 || n == 75);
    let (mut s, cam) = fixture::scene();
    if n == 75 {
        for i in 0..72 {
            let x = (i % 12) as f32 * 1.15 - 6.4;
            let z = (i / 12) as f32 * 1.15 - 3.2;
            s.add_object(
                Object::new(
                    primitives::cube(0.55),
                    Material::matte(Color::rgb(0.37, 0.43, 0.4)),
                )
                .with_transform(&Transform::at(Vec3::new(x, 0.3, z))),
            );
        }
    }
    let cpu = SoftwareBackend::new(384, 288);
    let retro = RetroSettings {
        vertex_snap: 0.,
        color_bits: 5,
        dither: true,
    };
    let fog = FogSettings {
        enabled: true,
        color: Color::rgb(0.18, 0.26, 0.32),
        start: 3.,
        end: 28.,
        opacity: 0.55,
    };
    for i in 0..32 {
        let frame = i % 24;
        s.objects[1].transform = Transform::at(Vec3::new(-1.5 + 3. * frame as f32 / 23., 1.25, 0.))
            .with_scale(Vec3::new(1.8, 2.5, 1.8))
            .to_matrix();
        let t = std::time::Instant::now();
        let fb = cpu.render_scene_with_effects(&s, &cam, retro, fog);
        let elapsed = t.elapsed().as_secs_f64() * 1000.;
        std::hint::black_box(fb);
        if i >= 8 {
            println!("{frame},{elapsed:.6}");
        }
    }
}
