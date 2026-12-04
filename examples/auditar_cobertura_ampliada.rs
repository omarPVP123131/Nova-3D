//! Expanded real CPU/GPU triangle coverage measurements against two reference models.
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
    use nova3d::{Camera, Color, Framebuffer, Light, Material, Object, Scene, SoftwareBackend};
    use std::fmt::Write;
    let dir = std::path::PathBuf::from(std::env::args().nth(1).ok_or("output dir required")?);
    std::fs::create_dir_all(&dir)?;
    let shapes: [(&str, [(f32, f32); 3]); 7] = [
        ("oblicuo", [(0.12, 0.16), (0.79, 0.32), (0.24, 0.86)]),
        ("diagonal", [(0.13, 0.13), (0.84, 0.85), (0.15, 0.87)]),
        ("pequeno", [(0.48, 0.48), (0.54, 0.49), (0.50, 0.54)]),
        ("delgado", [(0.12, 0.20), (0.89, 0.72), (0.87, 0.75)]),
        ("horizontal", [(0.16, 0.25), (0.83, 0.25), (0.35, 0.80)]),
        (
            "recorte_lateral",
            [(-0.15, 0.25), (0.72, 0.16), (0.35, 0.87)],
        ),
        (
            "recorte_cercano",
            [(0.24, 0.28), (0.84, 0.25), (0.36, 0.86)],
        ),
    ];
    let mut csv=String::from("width,height,projection,shape,offset,reverse,cpu_hits,gpu_hits,cpu_gpu_diff,model_cont_gpu_diff,model_q256_gpu_diff,common_depth_max,model_cont_hits,model_q256_hits\n");
    for (w, h) in [(64u32, 64u32), (97, 73)] {
        let cpu = SoftwareBackend::new(w, h);
        let gpu = GpuBackend::new(w, h).map_err(std::io::Error::other)?;
        println!("adapter={} size={}x{}", gpu.adapter_info, w, h);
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
            for (name, points) in shapes {
                for off in [-1. / 1024., 0., 1. / 1024., 1. / 256., 0.25] {
                    for reverse in [false, true] {
                        let vs = points
                            .into_iter()
                            .enumerate()
                            .map(|(i, (sx, sy))| {
                                let px = sx * w as f32 + off;
                                let py = sy * h as f32;
                                let d = if name == "recorte_cercano" && i == 0 {
                                    0.25
                                } else if persp {
                                    [3., 5., 8.][i]
                                } else {
                                    3.
                                };
                                let (x, y) = if persp {
                                    (
                                        (2. * px / w as f32 - 1.) * d * w as f32 / h as f32,
                                        (1. - 2. * py / h as f32) * d,
                                    )
                                } else {
                                    (px - w as f32 / 2., h as f32 / 2. - py)
                                };
                                Vertex::new(Vec3::new(x, y, -d), Vec3::new(0., 0., 1.), Vec2::ZERO)
                            })
                            .collect::<Vec<_>>();
                        let obj = Object::new(
                            Mesh::new(
                                vs,
                                if reverse {
                                    vec![0, 2, 1]
                                } else {
                                    vec![0, 1, 2]
                                },
                            ),
                            Material::matte(Color::WHITE),
                        );
                        let mut s = Scene::new();
                        s.background = Color::BLACK;
                        s.add_light(Light::ambient(Color::WHITE, 1.));
                        s.objects = vec![obj.clone()];
                        let c = cpu.render_scene_with_effects(
                            &s,
                            &cam,
                            RetroSettings::default(),
                            FogSettings::default(),
                        );
                        let g = gpu
                            .render_effects_with_depth(
                                &s,
                                &cam,
                                RetroSettings::default(),
                                FogSettings::default(),
                            )
                            .map_err(std::io::Error::other)?;
                        let t0 = model::project_object(&obj, &cam, w, h, 0, false);
                        let tq = model::project_object(&obj, &cam, w, h, 0, true);
                        let mut n = [0usize; 7];
                        let mut md = 0f32;
                        let mut modelmask = Framebuffer::new(w, h);
                        let mut diff = Framebuffer::new(w, h);
                        for i in 0..(w * h) as usize {
                            let (x, y) = (i % w as usize, i / w as usize);
                            let a = c.pixels[i].depth < 1.;
                            let b = g.pixels[i].depth < 1.;
                            let m = model::winner(&t0, x, y).is_some();
                            let q = model::winner(&tq, x, y).is_some();
                            n[0] += usize::from(a);
                            n[1] += usize::from(b);
                            n[2] += usize::from(a != b);
                            n[3] += usize::from(m != b);
                            n[4] += usize::from(q != b);
                            n[5] += usize::from(m);
                            n[6] += usize::from(q);
                            if a && b {
                                md = md.max((c.pixels[i].depth - g.pixels[i].depth).abs());
                            }
                            let v = if q { 255 } else { 0 };
                            modelmask.pixels[i].color = [v, v, v, 255];
                            diff.pixels[i].color = match (q, b) {
                                (true, true) => [215, 215, 215, 255],
                                (false, false) => [0, 0, 0, 255],
                                (true, false) => [255, 30, 30, 255],
                                (false, true) => [0, 200, 255, 255],
                            };
                        }
                        writeln!(
                            csv,
                            "{w},{h},{},{name},{off},{reverse},{},{},{},{},{},{md},{},{}",
                            if persp { "perspectiva" } else { "ortografica" },
                            n[0],
                            n[1],
                            n[2],
                            n[3],
                            n[4],
                            n[5],
                            n[6]
                        )?;
                        if persp && !reverse && w == 97 {
                            let prefix = if name == "recorte_cercano" && off == 0. {
                                Some("near")
                            } else if name == "recorte_lateral" && off == -1. / 1024. {
                                Some("lateral")
                            } else {
                                None
                            };
                            if let Some(prefix) = prefix {
                                c.save_png(dir.join(format!("{prefix}-cpu.png")))?;
                                g.save_png(dir.join(format!("{prefix}-gpu.png")))?;
                                modelmask.save_png(dir.join(format!("{prefix}-modelo.png")))?;
                                diff.save_png(dir.join(format!("{prefix}-diferencias.png")))?;
                            }
                        }
                    }
                }
            }
        }
    }
    std::fs::write(dir.join("cases.csv"), csv)?;
    Ok(())
}
