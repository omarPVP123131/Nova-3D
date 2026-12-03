//! Preserve the previous bilinear repeat algorithm, including alpha and seams.
use nova3d::texture::{FilterMode, Texture};
use nova3d::Color;

fn reference(tex: &Texture, u: f32, v: f32) -> Color {
    let u = u - u.floor();
    let v = v - v.floor();
    let fx = u * tex.width() as f32 - 0.5;
    let fy = (1.0 - v) * tex.height() as f32 - 0.5;
    let x0 = fx.floor() as i32;
    let y0 = fy.floor() as i32;
    let tx = fx - x0 as f32;
    let ty = fy - y0 as f32;
    let get = |x: i32, y: i32| {
        let mut x = x % tex.width() as i32;
        if x < 0 {
            x += tex.width() as i32;
        }
        let mut y = y % tex.height() as i32;
        if y < 0 {
            y += tex.height() as i32;
        }
        let p = tex.pixels()[(y as u32 * tex.width() + x as u32) as usize];
        [
            p[0] as f32 / 255.0,
            p[1] as f32 / 255.0,
            p[2] as f32 / 255.0,
            p[3] as f32 / 255.0,
        ]
    };
    let (c00, c10, c01, c11) = (
        get(x0, y0),
        get(x0 + 1, y0),
        get(x0, y0 + 1),
        get(x0 + 1, y0 + 1),
    );
    let mut acc = [0f32; 4];
    for i in 0..4 {
        let top = c00[i] * (1.0 - tx) + c10[i] * tx;
        let bot = c01[i] * (1.0 - tx) + c11[i] * tx;
        acc[i] = top * (1.0 - ty) + bot * ty;
    }
    Color::new(acc[0], acc[1], acc[2], acc[3])
}
fn bits(c: Color) -> [u32; 4] {
    [c.r.to_bits(), c.g.to_bits(), c.b.to_bits(), c.a.to_bits()]
}
#[test]
fn bilinear_is_bit_exact_for_repeat_seams_and_varied_dimensions() {
    let mut seed = 0x12345678u32;
    let mut rnd = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    let seams = [
        -100.0,
        -3.00001,
        -1.0,
        -0.99999994,
        -0.00000006,
        0.0,
        0.00000006,
        0.125,
        0.5,
        0.99999994,
        1.0,
        1.000001,
        11.7,
        65536.25,
    ];
    for (w, h) in [
        (1, 1),
        (1, 8),
        (7, 1),
        (2, 2),
        (3, 5),
        (7, 9),
        (16, 8),
        (31, 17),
    ] {
        let data = (0..w * h)
            .map(|_| {
                let r = rnd();
                [r as u8, (r >> 8) as u8, (r >> 16) as u8, (r >> 24) as u8]
            })
            .collect();
        let t = Texture::new(w, h, data);
        for u in seams {
            for v in seams {
                assert_eq!(
                    bits(t.sample(u, v, FilterMode::Bilinear)),
                    bits(reference(&t, u, v)),
                    "{w}x{h} u={u} v={v}"
                );
            }
        }
        for _ in 0..10000 {
            let u = (rnd() as i32 as f32) / 987654.0;
            let v = (rnd() as i32 as f32) / 987654.0;
            assert_eq!(
                bits(t.sample(u, v, FilterMode::Bilinear)),
                bits(reference(&t, u, v)),
                "{w}x{h} u={u} v={v}"
            );
        }
    }
}
