//! Controlled coverage experiment. Masks are real depth-readbacks. The two
//! reference masks are idealized geometry models, NOT replacement renderers.
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("requires --features gpu");
}
#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use nova3d::math::{Vec2, Vec3};
    use nova3d::mesh::{Mesh, Vertex};
    use nova3d::{fog::FogSettings, gpu_backend::GpuBackend, retro_style::RetroSettings};
    use nova3d::{Camera, Color, Framebuffer, Light, Material, Object, Scene, SoftwareBackend};
    use std::fmt::Write;
    const W: u32 = 64;
    const H: u32 = 64;
    let dir = std::path::PathBuf::from(std::env::args().nth(1).ok_or("output directory required")?);
    std::fs::create_dir_all(&dir)?;
    let cpu = SoftwareBackend::new(W, H);
    let gpu = GpuBackend::new(W, H).map_err(std::io::Error::other)?;
    println!("adapter={} 64x64", gpu.adapter_info);
    // Unit in world XY is exactly one output pixel for this orthographic camera.
    let cam = Camera::orthographic(Vec3::new(0., 0., 10.), Vec3::ZERO, 32., 32., 0.1, 100.);
    let settings = RetroSettings::default();
    let fog = FogSettings::default();
    fn make(points: &[(f32, f32); 4], indices: [usize; 3], col: Color) -> Object {
        let vs = indices.map(|i| {
            let (x, y) = points[i];
            Vertex::new(
                Vec3::new(x - 32., 32. - y, 0.),
                Vec3::new(0., 0., 1.),
                Vec2::ZERO,
            )
        });
        Object::new(Mesh::new(vs.to_vec(), vec![0, 1, 2]), Material::matte(col))
    }
    fn scene(objects: Vec<Object>) -> Scene {
        let mut s = Scene::new();
        s.background = Color::BLACK;
        s.add_light(Light::ambient(Color::WHITE, 1.));
        s.objects = objects;
        s
    }
    // Top-left convention in screen Y-down coordinates. Optional quantization
    // is a hypothesis only; it is not a claim about the adapter's internals.
    fn model(mut p: [(f32, f32); 3], x: usize, y: usize, quant: bool) -> bool {
        if quant {
            for a in &mut p {
                a.0 = (a.0 * 256.).round_ties_even() / 256.;
                a.1 = (a.1 * 256.).round_ties_even() / 256.;
            }
        }
        let e = |a: (f64, f64), b: (f64, f64), q: (f64, f64)| {
            (b.0 - a.0) * (q.1 - a.1) - (b.1 - a.1) * (q.0 - a.0)
        };
        let mut v = p.map(|a| (f64::from(a.0), f64::from(a.1)));
        if e(v[0], v[1], v[2]) < 0. {
            v.swap(1, 2);
        }
        let q = (x as f64 + 0.5, y as f64 + 0.5);
        (0..3).all(|i| {
            let a = v[i];
            let b = v[(i + 1) % 3];
            let z = e(a, b, q);
            let dx = b.0 - a.0;
            let dy = b.1 - a.1;
            z > 0. || (z == 0. && (dy < 0. || (dy == 0. && dx > 0.)))
        })
    }
    // Inclusive models intentionally omit production incremental f32 edge math;
    // CPU bounding boxes are also omitted, so discrepancies are informative.
    fn inclusive(p: [(f32, f32); 3], x: usize, y: usize, eps: f64) -> bool {
        let v = p.map(|a| (f64::from(a.0), f64::from(a.1)));
        let e = |a: (f64, f64), b: (f64, f64), q: (f64, f64)| {
            (b.0 - a.0) * (q.1 - a.1) - (b.1 - a.1) * (q.0 - a.0)
        };
        let area = e(v[0], v[1], v[2]);
        let q = (x as f64 + 0.5, y as f64 + 0.5);
        (0..3).all(|i| e(v[i], v[(i + 1) % 3], q) / area >= eps)
    }
    let offsets = [
        -0.01,
        -1. / 256.,
        -1. / 512.,
        -1. / 1024.,
        -1. / 32768.,
        -1. / 65536.,
        0.,
        1. / 65536.,
        1. / 32768.,
        1. / 1024.,
        1. / 512.,
        1. / 256.,
        0.01,
        0.125,
        0.5,
    ];
    let mut csv=String::from("axis,offset,reverse,cpu_a,gpu_a,cpu_b,gpu_b,mismatch_a,mismatch_b,cpu_overlap,gpu_overlap,cpu_missing_ideal_interior,gpu_missing_ideal_interior,ideal_a_mismatch_gpu,ideal_b_mismatch_gpu,q256_a_mismatch_gpu,q256_b_mismatch_gpu,order_cpu,order_gpu,cpu_strict_a_mismatch,cpu_strict_b_mismatch,cpu_eps_a_mismatch,cpu_eps_b_mismatch\n");
    for axis in ["x", "y"] {
        for off in offsets {
            for reverse in [false, true] {
                let (dx, dy) = if axis == "x" { (off, 0.) } else { (0., off) };
                let p = [
                    (12.5 + dx, 12.5 + dy),
                    (51.5 + dx, 12.5 + dy),
                    (51.5 + dx, 51.5 + dy),
                    (12.5 + dx, 51.5 + dy),
                ];
                let ia = if reverse { [0, 2, 1] } else { [0, 1, 2] };
                let ib = if reverse { [0, 3, 2] } else { [0, 2, 3] };
                let a = make(&p, ia, Color::RED);
                let b = make(&p, ib, Color::BLUE);
                let sa = scene(vec![a.clone()]);
                let sb = scene(vec![b.clone()]);
                let ca = cpu.render_scene_with_effects(&sa, &cam, settings, fog);
                let cb = cpu.render_scene_with_effects(&sb, &cam, settings, fog);
                let ga = gpu
                    .render_effects_with_depth(&sa, &cam, settings, fog)
                    .map_err(std::io::Error::other)?;
                let gb = gpu
                    .render_effects_with_depth(&sb, &cam, settings, fog)
                    .map_err(std::io::Error::other)?;
                let first = scene(vec![a.clone(), b.clone()]);
                let second = scene(vec![b, a]);
                let cf = cpu.render_scene_with_effects(&first, &cam, settings, fog);
                let cr = cpu.render_scene_with_effects(&second, &cam, settings, fog);
                let gf = gpu
                    .render_effects_with_depth(&first, &cam, settings, fog)
                    .map_err(std::io::Error::other)?;
                let gr = gpu
                    .render_effects_with_depth(&second, &cam, settings, fog)
                    .map_err(std::io::Error::other)?;
                let mut n = [0usize; 20];
                for i in 0..W as usize * H as usize {
                    let (x, y) = (i % W as usize, i / W as usize);
                    let (c0, g0, c1, g1) = (
                        ca.pixels[i].depth < 1.,
                        ga.pixels[i].depth < 1.,
                        cb.pixels[i].depth < 1.,
                        gb.pixels[i].depth < 1.,
                    );
                    n[0] += usize::from(c0);
                    n[1] += usize::from(g0);
                    n[2] += usize::from(c1);
                    n[3] += usize::from(g1);
                    n[4] += usize::from(c0 != g0);
                    n[5] += usize::from(c1 != g1);
                    n[6] += usize::from(c0 && c1);
                    n[7] += usize::from(g0 && g1);
                    let inner = (x as f32 + 0.5) > p[0].0
                        && (x as f32 + 0.5) < p[1].0
                        && (y as f32 + 0.5) > p[0].1
                        && (y as f32 + 0.5) < p[3].1;
                    n[8] += usize::from(inner && !c0 && !c1);
                    n[9] += usize::from(inner && !g0 && !g1);
                    let aa = ia.map(|j| p[j]);
                    let bb = ib.map(|j| p[j]);
                    n[10] += usize::from(model(aa, x, y, false) != g0);
                    n[11] += usize::from(model(bb, x, y, false) != g1);
                    n[12] += usize::from(model(aa, x, y, true) != g0);
                    n[13] += usize::from(model(bb, x, y, true) != g1);
                    n[14] += usize::from(cf.pixels[i].color != cr.pixels[i].color);
                    n[15] += usize::from(gf.pixels[i].color != gr.pixels[i].color);
                    n[16] += usize::from(inclusive(aa, x, y, 0.) != c0);
                    n[17] += usize::from(inclusive(bb, x, y, 0.) != c1);
                    n[18] += usize::from(inclusive(aa, x, y, -1e-6) != c0);
                    n[19] += usize::from(inclusive(bb, x, y, -1e-6) != c1);
                }
                write!(csv, "{axis},{off},{reverse}")?;
                for k in n {
                    write!(csv, ",{k}")?;
                }
                writeln!(csv)?;
                if axis == "x" && !reverse && (off == 0. || off == 1. / 1024. || off == -1. / 1024.)
                {
                    for (tag, f) in [
                        ("cpu-a", &ca),
                        ("gpu-a", &ga),
                        ("cpu-b", &cb),
                        ("gpu-b", &gb),
                        ("cpu-ab", &cf),
                        ("cpu-ba", &cr),
                        ("gpu-ab", &gf),
                        ("gpu-ba", &gr),
                    ] {
                        let label = if off < 0. {
                            "minus"
                        } else if off > 0. {
                            "plus"
                        } else {
                            "zero"
                        };
                        if tag.ends_with("-a") || tag.ends_with("-b") {
                            let mut mask = Framebuffer::new(W, H);
                            for (d, s) in mask.pixels.iter_mut().zip(&f.pixels) {
                                let v = if s.depth < 1. { 255 } else { 0 };
                                d.color = [v, v, v, 255];
                            }
                            mask.save_png(dir.join(format!("{label}-{tag}.png")))?;
                        } else {
                            f.save_png(dir.join(format!("{label}-{tag}.png")))?;
                        }
                    }
                }
            }
        }
    }
    std::fs::write(dir.join("cases.csv"), csv)?;
    Ok(())
}
