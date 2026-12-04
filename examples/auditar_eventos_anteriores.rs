//! Replay the 22 previously observed depth events, with an offline mask model.
#[cfg(feature = "gpu")]
#[path = "shadow_shared/mod.rs"]
mod fixture;
#[cfg(feature = "gpu")]
#[path = "cobertura_experimental/mod.rs"]
mod model;
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("requires --features gpu");
}
#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use nova3d::math::Vec3;
    use nova3d::{fog::FogSettings, gpu_backend::GpuBackend, retro_style::RetroSettings};
    use nova3d::{Color, Scene, SoftwareBackend, Transform};
    use std::fmt::Write;
    let mut args = std::env::args().skip(1);
    let input = args.next().ok_or("prior events.csv required")?;
    let out = args.next().ok_or("output CSV required")?;
    let raw = std::fs::read_to_string(input)?;
    let rows = raw
        .lines()
        .skip(1)
        .map(|s| s.split(',').collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let fog = FogSettings {
        enabled: true,
        color: Color::rgb(0.18, 0.26, 0.32),
        start: 3.,
        end: 28.,
        opacity: 0.55,
    };
    let retro = RetroSettings {
        vertex_snap: 0.,
        color_bits: 5,
        dither: true,
    };
    let mut csv=String::from("width,height,frame,x,y,old_cpu_tri,old_gpu_tri,near_tri,replay_cpu_depth,replay_gpu_depth,old_depths_reproduced,near_cpu,near_gpu,near_cont,near_q256,cont_winner,q256_winner,q256_depth,cont_matches_old_gpu_tri,q256_matches_old_gpu_tri\n");
    for (w, h) in [(320u32, 240u32), (257, 193), (640, 480)] {
        let cpu = SoftwareBackend::new(w, h);
        let gpu = GpuBackend::new(w, h).map_err(std::io::Error::other)?;
        println!("adapter={} size={w}x{h}", gpu.adapter_info);
        for r in &rows {
            if r[0].parse::<u32>()? != w || r[1].parse::<u32>()? != h {
                continue;
            }
            let frame = r[2].parse::<usize>()?;
            let x = r[3].parse::<usize>()?;
            let y = r[4].parse::<usize>()?;
            let old_cpu = r[5].parse::<f32>()?;
            let old_gpu = r[6].parse::<f32>()?;
            let (mut s, cam) = fixture::scene();
            s.objects[1].transform =
                Transform::at(Vec3::new(-1.5 + 3. * frame as f32 / 23., 1.25, 0.))
                    .with_scale(Vec3::new(1.8, 2.5, 1.8))
                    .to_matrix();
            let ca = cpu.render_scene_with_effects(&s, &cam, retro, fog);
            let ga = gpu
                .render_effects_with_depth(&s, &cam, retro, fog)
                .map_err(std::io::Error::other)?;
            let p = y * w as usize + x;
            let reproduced = (ca.pixels[p].depth - old_cpu).abs() < 1e-7
                && (ga.pixels[p].depth - old_gpu).abs() < 1e-7;
            let near = if old_cpu < old_gpu { r[9] } else { r[10] };
            let mut parts = near.split(':');
            let oi = parts.next().ok_or("missing obj")?.parse::<usize>()?;
            let ti = parts.next().ok_or("missing triangle")?.parse::<usize>()?;
            let mut one = s.objects[oi].clone();
            one.mesh.indices = one.mesh.indices[ti * 3..ti * 3 + 3].to_vec();
            let subset = Scene {
                objects: vec![one],
                lights: s.lights.clone(),
                background: s.background,
            };
            let cn = cpu
                .render_scene_with_effects(&subset, &cam, retro, fog)
                .pixels[p]
                .depth
                < 1.;
            let gn = gpu
                .render_effects_with_depth(&subset, &cam, retro, fog)
                .map_err(std::io::Error::other)?
                .pixels[p]
                .depth
                < 1.;
            let mut cont = Vec::new();
            let mut quant = Vec::new();
            for (i, o) in s.objects.iter().enumerate() {
                cont.extend(model::project_object(o, &cam, w, h, i, false));
                quant.extend(model::project_object(o, &cam, w, h, i, true));
            }
            let nc = cont
                .iter()
                .any(|t| t.object == oi && t.triangle == ti && t.sample(x, y).is_some());
            let nq = quant
                .iter()
                .any(|t| t.object == oi && t.triangle == ti && t.sample(x, y).is_some());
            let wc = model::winner(&cont, x, y);
            let wq = model::winner(&quant, x, y);
            let name = |v: Option<(usize, usize, f64)>| {
                v.map_or("none".to_string(), |(a, b, _)| format!("{a}:{b}"))
            };
            let cc = name(wc);
            let qc = name(wq);
            writeln!(csv,"{w},{h},{frame},{x},{y},{},{},{near},{},{},{reproduced},{cn},{gn},{nc},{nq},{cc},{qc},{},{},{}",r[9],r[10],ca.pixels[p].depth,ga.pixels[p].depth,wq.map_or(1.,|v|v.2),cc==r[10],qc==r[10])?;
        }
    }
    std::fs::write(out, csv)?;
    Ok(())
}
