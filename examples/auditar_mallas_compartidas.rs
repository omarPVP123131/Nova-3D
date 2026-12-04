//! Compare two independently rendered neighboring triangles against a model.
#[cfg(feature = "gpu")]
#[path = "cobertura_experimental/mod.rs"]
mod model;
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("requires --features gpu");
}
#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use nova3d::math::{Vec2, Vec3};
    use nova3d::mesh::{Mesh, Vertex};
    use nova3d::{fog::FogSettings, gpu_backend::GpuBackend, retro_style::RetroSettings};
    use nova3d::{Camera, Color, Light, Material, Object, Scene, SoftwareBackend};
    use std::fmt::Write;
    let output = std::env::args().nth(1).ok_or("output CSV required")?;
    let mut csv=String::from("width,height,projection,shape,offset,reverse,interior,cpu_interior_gaps,gpu_interior_gaps,model_interior_gaps,cpu_overlap,gpu_overlap,model_overlap,cpu_gpu_mask_diff,model_gpu_mask_diff\n");
    let shapes = [
        ("45", [(8.5, 8.5), (54.5, 8.5), (50.5, 50.5), (8.5, 54.5)]),
        (
            "skew",
            [(8.5, 10.5), (54.5, 14.5), (50.5, 50.5), (10.5, 55.5)],
        ),
        (
            "clip",
            [(-8.5, 10.5), (54.5, 14.5), (50.5, 50.5), (-4.5, 55.5)],
        ),
    ];
    for (w, h) in [(64u32, 64u32), (97, 73)] {
        let cpu = SoftwareBackend::new(w, h);
        let gpu = GpuBackend::new(w, h).map_err(std::io::Error::other)?;
        println!("adapter={} size={w}x{h}", gpu.adapter_info);
        for persp in [false, true] {
            let mut cam = if persp {
                Camera::new(
                    Vec3::ZERO,
                    Vec3::new(0., 0., -1.),
                    std::f32::consts::FRAC_PI_2,
                    w as f32 / h as f32,
                )
            } else {
                Camera::orthographic(
                    Vec3::ZERO,
                    Vec3::new(0., 0., -1.),
                    w as f32 / 2.,
                    h as f32 / 2.,
                    0.5,
                    30.,
                )
            };
            cam.near = 0.5;
            cam.far = 30.;
            for (name, base) in shapes {
                for off in [-1. / 1024., 0., 1. / 1024., 1. / 256.] {
                    for reverse in [false, true] {
                        let points =
                            base.map(|(x, y)| (x * w as f32 / 64. + off, y * h as f32 / 64.));
                        let make = |idx: [usize; 3]| {
                            let verts = idx.map(|i| {
                                let (px, py) = points[i];
                                let d = 4.;
                                let (x, y) = if persp {
                                    (
                                        (2. * px / w as f32 - 1.) * d * w as f32 / h as f32,
                                        (1. - 2. * py / h as f32) * d,
                                    )
                                } else {
                                    (px - w as f32 / 2., h as f32 / 2. - py)
                                };
                                Vertex::new(Vec3::new(x, y, -d), Vec3::new(0., 0., 1.), Vec2::ZERO)
                            });
                            Object::new(
                                Mesh::new(verts.to_vec(), vec![0, 1, 2]),
                                Material::matte(Color::WHITE),
                            )
                        };
                        let ids = if reverse {
                            [[0, 2, 1], [0, 3, 2]]
                        } else {
                            [[0, 1, 2], [0, 2, 3]]
                        };
                        let objects = ids.map(make);
                        let mut cpu_frames = Vec::new();
                        let mut gpu_frames = Vec::new();
                        let mut models = Vec::new();
                        for o in &objects {
                            let mut s = Scene::new();
                            s.background = Color::BLACK;
                            s.add_light(Light::ambient(Color::WHITE, 1.));
                            s.objects = vec![o.clone()];
                            cpu_frames.push(cpu.render_scene_with_effects(
                                &s,
                                &cam,
                                RetroSettings::default(),
                                FogSettings::default(),
                            ));
                            gpu_frames.push(
                                gpu.render_effects_with_depth(
                                    &s,
                                    &cam,
                                    RetroSettings::default(),
                                    FogSettings::default(),
                                )
                                .map_err(std::io::Error::other)?,
                            );
                            models.push(model::project_object(o, &cam, w, h, 0, true));
                        }
                        let mut n = [0usize; 9];
                        for y in 0..h as usize {
                            for x in 0..w as usize {
                                let i = y * w as usize + x;
                                let c = [
                                    cpu_frames[0].pixels[i].depth < 1.,
                                    cpu_frames[1].pixels[i].depth < 1.,
                                ];
                                let g = [
                                    gpu_frames[0].pixels[i].depth < 1.,
                                    gpu_frames[1].pixels[i].depth < 1.,
                                ];
                                let m = [
                                    model::winner(&models[0], x, y).is_some(),
                                    model::winner(&models[1], x, y).is_some(),
                                ];
                                // One pixel away from all continuous outer polygon edges; no perimeter
                                // sample is classified as an internal crack, even if quantization shifts it.
                                let q = (x as f64 + 0.5, y as f64 + 0.5);
                                let inner = (0..4).all(|j| {
                                    let a = points[j];
                                    let b = points[(j + 1) % 4];
                                    let dx = f64::from(b.0 - a.0);
                                    let dy = f64::from(b.1 - a.1);
                                    let e =
                                        dx * (q.1 - f64::from(a.1)) - dy * (q.0 - f64::from(a.0));
                                    e > (dx * dx + dy * dy).sqrt()
                                });
                                n[0] += usize::from(inner);
                                n[1] += usize::from(inner && !c[0] && !c[1]);
                                n[2] += usize::from(inner && !g[0] && !g[1]);
                                n[3] += usize::from(inner && !m[0] && !m[1]);
                                n[4] += usize::from(c[0] && c[1]);
                                n[5] += usize::from(g[0] && g[1]);
                                n[6] += usize::from(m[0] && m[1]);
                                n[7] += usize::from(c[0] != g[0]) + usize::from(c[1] != g[1]);
                                n[8] += usize::from(m[0] != g[0]) + usize::from(m[1] != g[1]);
                            }
                        }
                        write!(
                            csv,
                            "{w},{h},{},{name},{off},{reverse}",
                            if persp { "perspectiva" } else { "ortografica" }
                        )?;
                        for v in n {
                            write!(csv, ",{v}")?;
                        }
                        writeln!(csv)?;
                    }
                }
            }
        }
    }
    std::fs::write(output, csv)?;
    Ok(())
}
