//! Diagnostic: infer object/triangle winners by independently rendering each
//! object or triangle. Color/depth are from the same offscreen main pass.
#[cfg(feature = "gpu")]
#[path = "shadow_shared/mod.rs"]
mod fixture;
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("requires gpu feature");
}
#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use nova3d::{
        fog::FogSettings, gpu_backend::GpuBackend, math::Vec3, retro_style::RetroSettings, Color,
        Framebuffer, Scene, SoftwareBackend, Transform,
    };
    use std::fmt::Write;
    let out = std::path::PathBuf::from(std::env::args().nth(1).ok_or("output directory required")?);
    std::fs::create_dir_all(&out)?;
    let mut frame_csv=String::from("width,height,frame,common,coverage_mismatch,object_winner_mismatch,large_depth_error,max_depth_error,object_reconstruction_cpu,object_reconstruction_gpu\n");
    let mut event_csv=String::from("width,height,frame,x,y,cpu_depth,gpu_depth,cpu_obj,gpu_obj,cpu_tri,gpu_tri,cpu_tri_on_gpu,gpu_tri_on_cpu,cpu_winner_edge,gpu_winner_edge,triangle_reconstruction_cpu,triangle_reconstruction_gpu\n");
    let settings = RetroSettings {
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
    fn subset(s: &Scene, obj: usize, tri: Option<usize>) -> Scene {
        let mut o = s.objects[obj].clone();
        if let Some(t) = tri {
            o.mesh.indices = o.mesh.indices[t * 3..t * 3 + 3].to_vec();
        }
        Scene {
            objects: vec![o],
            lights: s.lights.clone(),
            background: s.background,
        }
    }
    fn argmin(v: &[Vec<f32>], p: usize) -> Option<usize> {
        let mut depth = 1f32;
        let mut best = None;
        for (i, plane) in v.iter().enumerate() {
            if plane[p] < depth {
                depth = plane[p];
                best = Some(i);
            }
        }
        best
    }
    fn edge(v: &[f32], p: usize, w: usize, h: usize) -> bool {
        let (x, y) = (p % w, p / w);
        if x == 0 || y == 0 || x + 1 >= w || y + 1 >= h {
            return true;
        }
        for dy in -1isize..=1 {
            for dx in -1isize..=1 {
                let n = ((y as isize + dy) * w as isize + x as isize + dx) as usize;
                if v[n] >= 1. {
                    return true;
                }
            }
        }
        false
    }
    for (w, h) in [(320, 240), (257, 193), (640, 480)] {
        let cpu = SoftwareBackend::new(w, h);
        let gpu = GpuBackend::new(w, h).map_err(std::io::Error::other)?;
        println!("adapter={} size={w}x{h}", gpu.adapter_info);
        let (mut scene, cam) = fixture::scene();
        for frame in 0..24 {
            scene.objects[1].transform =
                Transform::at(Vec3::new(-1.5 + 3.0 * frame as f32 / 23., 1.25, 0.))
                    .with_scale(Vec3::new(1.8, 2.5, 1.8))
                    .to_matrix();
            let a = cpu.render_scene_with_effects(&scene, &cam, settings, fog);
            let b = gpu
                .render_effects_with_depth(&scene, &cam, settings, fog)
                .map_err(std::io::Error::other)?;
            let mut ca = Vec::new();
            let mut gb = Vec::new();
            for id in 0..scene.objects.len() {
                let s = subset(&scene, id, None);
                ca.push(
                    cpu.render_scene_with_effects(&s, &cam, settings, fog)
                        .pixels
                        .into_iter()
                        .map(|p| p.depth)
                        .collect::<Vec<_>>(),
                );
                gb.push(
                    gpu.render_effects_with_depth(&s, &cam, settings, fog)
                        .map_err(std::io::Error::other)?
                        .pixels
                        .into_iter()
                        .map(|p| p.depth)
                        .collect::<Vec<_>>(),
                );
            }
            let (mut common, mut cov, mut iddiff, mut maxerr, mut recona, mut reconb) =
                (0usize, 0usize, 0usize, 0f32, 0usize, 0usize);
            let mut events = Vec::new();
            for p in 0..a.pixels.len() {
                let da = a.pixels[p].depth;
                let db = b.pixels[p].depth;
                let ia = argmin(&ca, p);
                let ib = argmin(&gb, p);
                cov += usize::from((da < 1.) != (db < 1.));
                iddiff += usize::from(ia != ib);
                recona += usize::from((ia.map_or(1., |i| ca[i][p]) - da).abs() > 1e-6);
                reconb += usize::from((ib.map_or(1., |i| gb[i][p]) - db).abs() > 1e-6);
                if da < 1. && db < 1. {
                    common += 1;
                    let d = (da - db).abs();
                    maxerr = maxerr.max(d);
                    if d > 1e-5 {
                        events.push((p, da, db, ia, ib));
                    }
                }
            }
            writeln!(
                frame_csv,
                "{w},{h},{frame},{common},{cov},{iddiff},{},{maxerr},{recona},{reconb}",
                events.len()
            )?;
            if !events.is_empty() {
                // Render all original triangles separately; these independent masks
                // are diagnostic and are not assumed to reproduce every GPU tie case.
                let mut ta = Vec::new();
                let mut tb = Vec::new();
                let mut names = Vec::new();
                for obj in 0..scene.objects.len() {
                    for tri in 0..scene.objects[obj].mesh.triangle_count() {
                        let s = subset(&scene, obj, Some(tri));
                        ta.push(
                            cpu.render_scene_with_effects(&s, &cam, settings, fog)
                                .pixels
                                .into_iter()
                                .map(|p| p.depth)
                                .collect::<Vec<_>>(),
                        );
                        tb.push(
                            gpu.render_effects_with_depth(&s, &cam, settings, fog)
                                .map_err(std::io::Error::other)?
                                .pixels
                                .into_iter()
                                .map(|p| p.depth)
                                .collect::<Vec<_>>(),
                        );
                        names.push(format!("{obj}:{tri}"));
                    }
                }
                if w == 320 && h == 240 {
                    a.save_png(out.join(format!("cpu-{frame:03}.png")))?;
                    b.save_png(out.join(format!("gpu-{frame:03}.png")))?;
                }
                for (p, da, db, ia, ib) in events {
                    let (a_id, b_id) = (argmin(&ta, p), argmin(&tb, p));
                    let name = |i: Option<usize>| i.map_or("none", |v| names[v].as_str());
                    let on_gpu = a_id.is_some_and(|i| tb[i][p] < 1.);
                    let on_cpu = b_id.is_some_and(|i| ta[i][p] < 1.);
                    let ea = a_id.is_some_and(|i| edge(&ta[i], p, w as usize, h as usize));
                    let eb = b_id.is_some_and(|i| edge(&tb[i], p, w as usize, h as usize));
                    let ra = a_id.map_or(1., |i| ta[i][p]);
                    let rb = b_id.map_or(1., |i| tb[i][p]);
                    writeln!(event_csv,"{w},{h},{frame},{},{},{da},{db},{},{},{},{},{on_gpu},{on_cpu},{ea},{eb},{},{}",p%(w as usize),p/(w as usize),ia.map_or(-1,|i|i as i32),ib.map_or(-1,|i|i as i32),name(a_id),name(b_id),(ra-da).abs(),(rb-db).abs())?;
                    if w == 320 && h == 240 {
                        if let (Some(i), Some(j)) = (a_id, b_id) {
                            for (tag, depth) in [
                                ("cpu-winner-cpu", &ta[i]),
                                ("cpu-winner-gpu", &tb[i]),
                                ("gpu-winner-cpu", &ta[j]),
                                ("gpu-winner-gpu", &tb[j]),
                            ] {
                                let mut mask = Framebuffer::new(w, h);
                                for (dst, &d) in mask.pixels.iter_mut().zip(depth) {
                                    let v = if d < 1. { 255 } else { 0 };
                                    dst.color = [v, v, v, 255];
                                }
                                mask.save_png(out.join(format!(
                                    "mask-{frame:03}-{}-{}-{tag}.png",
                                    p % w as usize,
                                    p / w as usize
                                )))?;
                            }
                        }
                    }
                }
            }
            println!("size={w}x{h} frame={frame} common={common} coverage={cov} winner={iddiff} max_depth={maxerr}");
        }
    }
    std::fs::write(out.join("frames.csv"), frame_csv)?;
    std::fs::write(out.join("events.csv"), event_csv)?;
    Ok(())
}
