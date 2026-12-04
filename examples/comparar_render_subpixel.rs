//! Full framebuffer comparison CPU/GPU; saves summary and selected real captures.
#[cfg(feature = "gpu")]
#[path = "shadow_shared/mod.rs"]
mod fixture;
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("requires --features gpu");
}
#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use nova3d::math::Vec3;
    use nova3d::{fog::FogSettings, gpu_backend::GpuBackend, retro_style::RetroSettings};
    use nova3d::{Color, Framebuffer, SoftwareBackend, Transform};
    use std::fmt::Write;
    let mut args = std::env::args().skip(1);
    let dir = std::path::PathBuf::from(args.next().ok_or("output dir")?);
    let old = std::fs::read_to_string(args.next().ok_or("prior events.csv")?)?;
    std::fs::create_dir_all(&dir)?;
    let events = old
        .lines()
        .skip(1)
        .map(|l| l.split(',').take(5).map(str::to_owned).collect::<Vec<_>>())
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
    let mut frames=String::from("width,height,frame,cpu_hits,gpu_hits,coverage_diff,common,large_depth_error,max_depth_error,rgb_sum,rgb_over16,gpu_color_hash,gpu_depth_hash,cpu_color_hash\n");
    let mut out_events = String::from(
        "width,height,frame,x,y,cpu_depth,gpu_depth,depth_error,cpu_covered,gpu_covered\n",
    );
    fn depth_hash(f: &Framebuffer) -> u64 {
        let mut h = 0xcbf29ce484222325u64;
        for p in &f.pixels {
            for b in p.depth.to_bits().to_le_bytes() {
                h ^= b as u64;
                h = h.wrapping_mul(0x100000001b3);
            }
        }
        h
    }
    for (w, h) in [(320u32, 240u32), (257, 193), (640, 480)] {
        let cpu = SoftwareBackend::new(w, h);
        let gpu = GpuBackend::new(w, h).map_err(std::io::Error::other)?;
        println!("adapter={} size={w}x{h}", gpu.adapter_info);
        let (mut scene, cam) = fixture::scene();
        for frame in 0..24 {
            scene.objects[1].transform =
                Transform::at(Vec3::new(-1.5 + 3. * frame as f32 / 23., 1.25, 0.))
                    .with_scale(Vec3::new(1.8, 2.5, 1.8))
                    .to_matrix();
            let c = cpu.render_scene_with_effects(&scene, &cam, retro, fog);
            let g = gpu
                .render_effects_with_depth(&scene, &cam, retro, fog)
                .map_err(std::io::Error::other)?;
            let (mut ch, mut gh, mut cov, mut common, mut large, mut maxd, mut sum, mut high) =
                (0usize, 0usize, 0usize, 0usize, 0usize, 0f32, 0u64, 0usize);
            for (a, b) in c.pixels.iter().zip(&g.pixels) {
                let (x, y) = (a.depth < 1., b.depth < 1.);
                ch += usize::from(x);
                gh += usize::from(y);
                cov += usize::from(x != y);
                if x && y {
                    common += 1;
                    let d = (a.depth - b.depth).abs();
                    large += usize::from(d > 1e-5);
                    maxd = maxd.max(d);
                }
                let ds = [
                    a.color[0].abs_diff(b.color[0]),
                    a.color[1].abs_diff(b.color[1]),
                    a.color[2].abs_diff(b.color[2]),
                ];
                sum += ds.iter().map(|&v| v as u64).sum::<u64>();
                high += usize::from(*ds.iter().max().unwrap() > 16);
            }
            writeln!(
                frames,
                "{w},{h},{frame},{ch},{gh},{cov},{common},{large},{maxd},{sum},{high},{},{},{}",
                g.hash(),
                depth_hash(&g),
                c.hash()
            )?;
            for e in &events {
                if e[0].parse::<u32>()? == w
                    && e[1].parse::<u32>()? == h
                    && e[2].parse::<usize>()? == frame
                {
                    let x = e[3].parse::<usize>()?;
                    let y = e[4].parse::<usize>()?;
                    let i = y * w as usize + x;
                    let a = c.pixels[i].depth;
                    let b = g.pixels[i].depth;
                    writeln!(
                        out_events,
                        "{w},{h},{frame},{x},{y},{a},{b},{},{},{}",
                        (a - b).abs(),
                        a < 1.,
                        b < 1.
                    )?;
                }
            }
            if w == 320 && [8, 10, 17].contains(&frame) {
                c.save_png(dir.join(format!("cpu-{frame:03}.png")))?;
                g.save_png(dir.join(format!("gpu-{frame:03}.png")))?;
            }
        }
    }
    std::fs::write(dir.join("frames.csv"), frames)?;
    std::fs::write(dir.join("events.csv"), out_events)?;
    Ok(())
}
