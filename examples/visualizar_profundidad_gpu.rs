//! Real offscreen GPU depth, displayed with a fixed linear contrast window.
//! cargo run --release --features gpu --example visualizar_profundidad_gpu -- DIR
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
        gpu_backend::GpuBackend, retro_style::RetroSettings, Backend, Framebuffer, SoftwareBackend,
    };
    let out = std::path::PathBuf::from(std::env::args().nth(1).ok_or("output directory required")?);
    std::fs::create_dir_all(&out)?;
    let (scene, camera) = fixture::scene();
    let cpu = SoftwareBackend::new(320, 240);
    let gpu = GpuBackend::new(320, 240).map_err(std::io::Error::other)?;
    println!(
        "adapter={}; camera fixed; no shadow map; perspective; 320x240",
        gpu.adapter_info
    );
    let frame = cpu.render_scene(&scene, &camera);
    let color = gpu.render_scene(&scene, &camera);
    let depths = gpu
        .render_depth_readback(&scene, &camera, RetroSettings::default())
        .map_err(std::io::Error::other)?;
    frame.save_png(out.join("cpu-color.png"))?;
    color.save_png(out.join("gpu-color.png"))?;
    let mut ac = Framebuffer::new(320, 240);
    let mut ag = Framebuffer::new(320, 240);
    let shade = |d: f32| {
        if d >= 1.0 {
            0
        } else {
            (((1.0 - d) / 0.03).clamp(0., 1.) * 255.).round() as u8
        }
    };
    let mut common = 0;
    let mut mismatch = 0;
    let mut err = 0f32;
    for ((p, (&d, a)), b) in frame
        .pixels
        .iter()
        .zip(depths.iter().zip(ac.pixels.iter_mut()))
        .zip(ag.pixels.iter_mut())
    {
        let x = shade(p.depth);
        let y = shade(d);
        a.color = [x, x, x, 255];
        b.color = [y, y, y, 255];
        mismatch += usize::from((p.depth < 1.) != (d < 1.));
        if p.depth < 1. && d < 1. {
            common += 1;
            err = err.max((p.depth - d).abs());
        }
    }
    ac.save_png(out.join("cpu-depth.png"))?;
    ag.save_png(out.join("gpu-depth.png"))?;
    println!("common={common} coverage_mismatch={mismatch} max_depth_error={err}");
    Ok(())
}
