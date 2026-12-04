//! Isolate full/object/triangle winners for the the large 128² shadow texel discrepancy, with real CPU/GPU per triangle.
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
    let t = -1.1 + 2.2 * 4f32 / 11.;
    let cam = shadow_shared::light_camera(&mut s, t);
    let size = 128u32;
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
    let coordinates = [(63usize, 43usize)];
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

