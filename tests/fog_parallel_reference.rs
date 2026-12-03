use nova3d::fog::{apply_fog, view_distance, FogSettings};
use nova3d::math::Vec3;
use nova3d::{Camera, Color, Framebuffer};

fn reference(f: &mut Framebuffer, c: &Camera, config: FogSettings) {
    let Some(config) = config.validated(c) else {
        return;
    };
    let rgb = [config.color.r, config.color.g, config.color.b];
    for p in &mut f.pixels {
        if !p.depth.is_finite() || p.depth >= 1.0 || p.depth < 0.0 {
            continue;
        }
        let d = view_distance(p.depth, c);
        let factor =
            ((d - config.start) / (config.end - config.start)).clamp(0.0, 1.0) * config.opacity;
        for (i, v) in rgb.iter().enumerate() {
            let base = p.color[i] as f32 / 255.0;
            p.color[i] = ((base + (v - base) * factor).clamp(0.0, 1.0) * 255.0).round() as u8;
        }
    }
}
#[test]
fn parallel_and_serial_fog_are_exact_including_alpha_depth_background_and_invalid_inputs() {
    let mut camera = Camera::new(Vec3::new(0., 0., 4.), Vec3::ZERO, 1., 1.);
    camera.near = 0.1;
    camera.far = 50.;
    let conf = FogSettings {
        enabled: true,
        color: Color::rgb(0.23, 0.38, 0.67),
        start: 2.,
        end: 35.,
        opacity: 0.73,
    };
    for ortho in [false, true] {
        let mut c = camera.clone();
        if ortho {
            c.ortho = Some((-1., 1., -1., 1.));
        }
        for (w, h) in [(32, 16), (256, 256), (384, 288)] {
            let mut initial = Framebuffer::new(w, h);
            let mut state = 0x12345678u32;
            for (i, p) in initial.pixels.iter_mut().enumerate() {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                p.color = [
                    state as u8,
                    (state >> 8) as u8,
                    (state >> 16) as u8,
                    (state >> 24) as u8,
                ];
                p.depth = match i % 19 {
                    0 => f32::NAN,
                    1 => f32::INFINITY,
                    2 => -0.1,
                    3 => 1.0,
                    _ => (state % 100000) as f32 / 100000.,
                };
            }
            for config in [
                conf,
                FogSettings {
                    enabled: false,
                    ..conf
                },
                FogSettings {
                    start: f32::NAN,
                    ..conf
                },
            ] {
                let mut expected = Framebuffer::new(w, h);
                expected.pixels.clone_from(&initial.pixels);
                reference(&mut expected, &c, config);
                for threads in [1, 2] {
                    let mut actual = Framebuffer::new(w, h);
                    actual.pixels.clone_from(&initial.pixels);
                    rayon::ThreadPoolBuilder::new()
                        .num_threads(threads)
                        .build()
                        .unwrap()
                        .install(|| apply_fog(&mut actual, &c, config));
                    for (a, b) in actual.pixels.iter().zip(&expected.pixels) {
                        assert_eq!(a.color, b.color);
                        assert_eq!(a.depth.to_bits(), b.depth.to_bits());
                    }
                }
            }
        }
    }
}
