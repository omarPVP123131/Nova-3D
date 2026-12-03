//! Real 3D fixed-camera depth diagnosis. Exact coplanarity is not a supported
//! cross-backend tie rule; near/far separation should instead be order-invariant.
//! cargo run --release --features gpu --example visualizar_coplanar_3d -- OUT
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("requires gpu feature");
}
#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use nova3d::gpu_backend::GpuBackend;
    use nova3d::math::{Vec2, Vec3};
    use nova3d::mesh::{Mesh, Vertex};
    use nova3d::{Backend, Camera, Color, Light, Material, Object, Scene, SoftwareBackend};
    use std::{fmt::Write, path::PathBuf};
    fn object(points: [(f32, f32); 3], color: Color, dx: f32, offset: f32) -> Object {
        let v = points.map(|(x, y)| {
            let x = x + dx;
            Vertex::new(
                Vec3::new(x, y, 0.30 * x + 0.18 * y + offset),
                Vec3::new(-0.30, -0.18, 1.).normalize(),
                Vec2::ZERO,
            )
        });
        Object::new(Mesh::new(v.to_vec(), vec![0, 1, 2]), Material::matte(color))
    }
    let out = PathBuf::from(std::env::args().nth(1).ok_or("OUT required")?);
    std::fs::create_dir_all(&out)?;
    let (w, h) = (320, 240);
    let cpu = SoftwareBackend::new(w, h);
    let gpu = GpuBackend::new(w, h).map_err(std::io::Error::other)?;
    let camera = Camera::new(
        Vec3::new(0., 0., 6.),
        Vec3::ZERO,
        50f32.to_radians(),
        w as f32 / h as f32,
    );
    let mut scene = Scene::new();
    scene.background = Color::rgb(0.08, 0.11, 0.14);
    scene.add_light(Light::ambient(Color::WHITE, 1.));
    println!(
        "adapter={} resolution={}x{} fixed_camera=true",
        gpu.adapter_info, w, h
    );
    let mut csv=String::from("case,frame,overlap_cpu,blue_late_cpu,near_blue_cpu,near_blue_gpu,cpu_order_diff,gpu_order_diff,cpu_gpu_mean_rgb,cpu_gpu_high24\n");
    for (case, offset) in [
        ("coplanar", 0.),
        ("near", 0.01),
        ("near001", 0.001),
        ("near0001", 0.0001),
        ("near00001", 0.00001),
    ] {
        for i in 0..24 {
            let dx = -0.35 + i as f32 * 0.7 / 23.;
            let red = object([(-2.1, -1.6), (2.2, -1.2), (-1.8, 1.7)], Color::RED, 0., 0.);
            let blue = object(
                [(-1.8, -1.4), (2.1, -1.), (-1.45, 1.6)],
                Color::BLUE,
                dx,
                offset,
            );
            scene.objects = vec![red.clone()];
            let a = cpu.render_scene(&scene, &camera);
            scene.objects = vec![blue.clone()];
            let b = cpu.render_scene(&scene, &camera);
            scene.objects = vec![red.clone(), blue.clone()];
            let c = cpu.render_scene(&scene, &camera);
            let g = gpu.render_scene(&scene, &camera);
            scene.objects = vec![blue, red];
            let d = cpu.render_scene(&scene, &camera);
            let h2 = gpu.render_scene(&scene, &camera);
            let mut overlap = 0;
            let mut late = 0;
            let mut near_gpu = 0;
            let mut near_cpu = 0;
            let mut cpu_diff = 0;
            let mut gpu_diff = 0;
            let mut sum = 0u64;
            let mut high = 0;
            for ((((a, b), c), g), (d, h2)) in a
                .pixels
                .iter()
                .zip(&b.pixels)
                .zip(&c.pixels)
                .zip(&g.pixels)
                .zip(d.pixels.iter().zip(&h2.pixels))
            {
                if a.depth < 1. && b.depth < 1. {
                    overlap += 1;
                    if c.color[2] > 200 {
                        late += 1;
                        near_cpu += 1;
                    }
                    if g.color[2] > 200 {
                        near_gpu += 1;
                    }
                }
                cpu_diff += usize::from(c.color != d.color);
                gpu_diff += usize::from(g.color != h2.color);
                let dif = [
                    c.color[0].abs_diff(g.color[0]),
                    c.color[1].abs_diff(g.color[1]),
                    c.color[2].abs_diff(g.color[2]),
                ];
                sum += dif.iter().map(|&x| u64::from(x)).sum::<u64>();
                high += usize::from(*dif.iter().max().unwrap() > 24);
            }
            let mean = sum as f64 / (w * h * 3) as f64;
            writeln!(csv,"{case},{i},{overlap},{late},{near_cpu},{near_gpu},{cpu_diff},{gpu_diff},{mean:.6},{high}")?;
            for (name, frame) in [("cpu", &c), ("gpu", &g)] {
                frame.save_png(out.join(format!("{case}-{name}-{i:03}.png")))?;
            }
        }
    }
    std::fs::write(out.join("resultados.csv"), csv)?;
    Ok(())
}
