//! Isolate full/object/triangle winners for the three previously reported texels.
#[cfg(feature = "gpu")]
#[path = "cobertura_experimental/mod.rs"]
mod model;
#[cfg(feature = "gpu")]
mod shadow_shared;
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("requires gpu");
}
#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use nova3d::{gpu_backend::GpuBackend, Scene};
    use std::io::Write;
    let root = std::path::PathBuf::from(std::env::args().nth(1).ok_or("output directory")?);
    std::fs::create_dir_all(&root)?;
    let (mut s, _) = shadow_shared::scene();
    let t = -1.1 + 2.2 * 5f32 / 11.;
    let cam = shadow_shared::light_camera(&mut s, t);
    let size = 256u32;
    let gpu = GpuBackend::new(size, size).map_err(std::io::Error::other)?;
    println!(
        "adapter={} light t={t} shadow map {size}x{size}",
        gpu.adapter_info
    );
    let capture = |scene: &Scene| {
        let c = shadow_shared::cpu_shadow(scene, &cam, size);
        gpu.render_shadow_map_on_gpu(
            scene,
            cam.view_projection(),
            size,
            size,
            shadow_shared::BIAS,
            1,
            shadow_shared::DARKNESS,
        );
        let g = gpu.read_current_shadow_map().unwrap();
        (c, g)
    };
    let (cpu, gpu_full) = capture(&s);
    for (name, vals) in [("cpu", &cpu), ("gpu", &gpu_full)] {
        let mut f = std::fs::File::create(root.join(format!("shadow-{name}.f32le")))?;
        for v in vals {
            f.write_all(&v.to_le_bytes())?;
        }
    }
    let coordinates = [(162usize, 94usize), (161, 95), (160, 96)];
    for (x, y) in coordinates {
        let i = y * size as usize + x;
        println!(
            "FULL {x} {y}: cpu={:.9} gpu={:.9} error={:.9}",
            cpu[i],
            gpu_full[i],
            (cpu[i] - gpu_full[i]).abs()
        );
    }
    for (oid, obj) in s.objects.iter().enumerate() {
        let mut one = Scene::new();
        one.objects = vec![obj.clone()];
        let (c, g) = capture(&one);
        for (x, y) in coordinates {
            let i = y * size as usize + x;
            if c[i] < 1. || g[i] < 1. {
                println!("OBJECT {oid} {x} {y} cpu={:.9} gpu={:.9}", c[i], g[i]);
            }
        }
        for tid in 0..obj.mesh.triangle_count() {
            let mut part = obj.clone();
            part.mesh.indices = part.mesh.indices[tid * 3..tid * 3 + 3].to_vec();
            one.objects = vec![part.clone()];
            let (c, g) = capture(&one);
            for (x, y) in coordinates {
                let i = y * size as usize + x;
                if c[i] < 1. || g[i] < 1. {
                    println!(
                        "TRI object={oid} triangle={tid} pixel={x},{y} cpu={:.9} gpu={:.9}",
                        c[i], g[i]
                    );
                    trace_f32(&part, &cam, x, y);
                    for quant in [false, true] {
                        for tri in model::project_object(&part, &cam, size, size, oid, quant) {
                            println!(
                                " MODEL quant={quant} coords={:?} depths={:?} sample={:?}",
                                tri.p,
                                tri.d,
                                tri.sample(x, y)
                            );
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

#[cfg(feature = "gpu")]
fn trace_f32(obj: &nova3d::Object, cam: &nova3d::Camera, x: usize, y: usize) {
    use nova3d::{
        clip::{clip_triangle, ClipVertex},
        math::{Vec2, Vec3, Vec4},
        rasterizer::project,
        Color,
    };
    let (a, b, c) = obj.mesh.triangles().next().unwrap();
    let vs = [a, b, c].map(|i| {
        let wp = obj
            .transform
            .transform_point(obj.mesh.vertices[i as usize].position);
        ClipVertex {
            clip: cam
                .view_projection()
                .transform_vec4(Vec4::from_vec3(wp, 1.)),
            world_pos: wp,
            normal: Vec3::ZERO,
            uv: Vec2::ZERO,
            color: Color::WHITE,
        }
    });
    let poly = clip_triangle(vs[0], vs[1], vs[2]);
    let edge = |a: (f32, f32), b: (f32, f32), c: (f32, f32)| {
        (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
    };
    for i in 1..poly.len().saturating_sub(1) {
        let v = [
            project(&poly[0], 256., 256.),
            project(&poly[i], 256., 256.),
            project(&poly[i + 1], 256., 256.),
        ];
        let p = v.map(|a| (a.sx, a.sy));
        let area = edge(p[0], p[1], p[2]);
        if area.abs() < 1e-8 {
            continue;
        }
        let xmin = p
            .iter()
            .map(|p| p.0)
            .fold(f32::INFINITY, f32::min)
            .floor()
            .max(0.) as usize;
        if x < xmin {
            continue;
        }
        let yy = y as f32 + 0.5;
        let xx = x as f32 + 0.5;
        let start = (xmin as f32 + 0.5, yy);
        let mut e1 = edge(p[2], p[0], start);
        let mut e2 = edge(p[0], p[1], start);
        for _ in xmin..x {
            e1 += p[2].1 - p[0].1;
            e2 += p[0].1 - p[1].1;
        }
        let value = |u: f32, w: f32| {
            v[0].depth
                + (u * (1.0 / area)) * (v[1].depth - v[0].depth)
                + (w * (1.0 / area)) * (v[2].depth - v[0].depth)
        };
        let inc = value(e1, e2);
        let direct = value(edge(p[2], p[0], (xx, yy)), edge(p[0], p[1], (xx, yy)));
        if (inc - direct).abs() > 1e-6 {
            println!(" F32_TRACE fan={i} area={area:.8} xmin={xmin} steps={} inc={inc:.9} direct={direct:.9}",x-xmin);
        }
    }
}
