//! A fixed-camera moving object, with matched color and depth per render.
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
        Framebuffer, SoftwareBackend, Transform,
    };
    use std::fmt::Write;
    let out = std::path::PathBuf::from(std::env::args().nth(1).ok_or("output directory required")?);
    std::fs::create_dir_all(&out)?;
    let (mut scene, cam) = fixture::scene();
    let cpu = SoftwareBackend::new(320, 240);
    let gpu = GpuBackend::new(320, 240).map_err(std::io::Error::other)?;
    println!(
        "adapter={} 320x240 24 frames camera fixed, moving central cube",
        gpu.adapter_info
    );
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
    let mut csv = String::from("frame,common,coverage_mismatch,max_depth_error,depth_over_1e-5,max_x,max_y,mean_full_rgb\n");
    for i in 0..24 {
        let t = i as f32 / 23.;
        let tr =
            Transform::at(Vec3::new(-1.5 + 3.0 * t, 1.25, 0.)).with_scale(Vec3::new(1.8, 2.5, 1.8));
        scene.objects[1].transform = tr.to_matrix();
        let a = cpu.render_scene_with_effects(&scene, &cam, settings, fog);
        let b = gpu
            .render_effects_with_depth(&scene, &cam, settings, fog)
            .map_err(std::io::Error::other)?;
        a.save_png(out.join(format!("cpu-color-{i:03}.png")))?;
        b.save_png(out.join(format!("gpu-color-{i:03}.png")))?;
        let mut ad = Framebuffer::new(320, 240);
        let mut bd = Framebuffer::new(320, 240);
        let (mut common, mut mismatch, mut maxerr, mut rgb) = (0usize, 0usize, 0f32, 0u64);
        let (mut high, mut max_index) = (0usize, 0usize);
        let shade = |d: f32| {
            if d >= 1.0 {
                0
            } else {
                (((1.0 - d) / 0.03).clamp(0., 1.) * 255.).round() as u8
            }
        };
        for (index, (((x, y), p), q)) in a
            .pixels
            .iter()
            .zip(&b.pixels)
            .zip(ad.pixels.iter_mut())
            .zip(bd.pixels.iter_mut())
            .enumerate()
        {
            let v = shade(x.depth);
            let w = shade(y.depth);
            p.color = [v, v, v, 255];
            q.color = [w, w, w, 255];
            mismatch += usize::from((x.depth < 1.) != (y.depth < 1.));
            if x.depth < 1. && y.depth < 1. {
                common += 1;
                let diff = (x.depth - y.depth).abs();
                high += usize::from(diff > 1e-5);
                if diff > maxerr {
                    maxerr = diff;
                    max_index = index;
                }
            }
            rgb += (0..3)
                .map(|j| u64::from(x.color[j].abs_diff(y.color[j])))
                .sum::<u64>();
        }
        ad.save_png(out.join(format!("cpu-depth-{i:03}.png")))?;
        bd.save_png(out.join(format!("gpu-depth-{i:03}.png")))?;
        writeln!(
            csv,
            "{i},{common},{mismatch},{maxerr},{high},{},{},{:.6}",
            max_index % 320,
            max_index / 320,
            rgb as f64 / (320. * 240. * 3.)
        )?;
    }
    std::fs::write(out.join("resultados.csv"), csv)?;
    Ok(())
}
