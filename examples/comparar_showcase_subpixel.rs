//! Capture the existing golden showcase without modifying its expected hash.
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("requires --features gpu");
}
#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use nova3d::{fog::FogSettings, gpu_backend::GpuBackend, retro_style::RetroSettings, Renderer};
    let dir = std::path::PathBuf::from(std::env::args().nth(1).ok_or("output directory")?);
    std::fs::create_dir_all(&dir)?;
    let (scene, cam) = nova3d::showcase::showcase_scene(4. / 3.);
    let cpu = Renderer::new(256, 192).render(&scene, &cam);
    let gpu = GpuBackend::new(256, 192).map_err(std::io::Error::other)?;
    let frame = gpu
        .render_effects_with_depth(
            &scene,
            &cam,
            RetroSettings::default(),
            FogSettings::default(),
        )
        .map_err(std::io::Error::other)?;
    cpu.save_png(dir.join("showcase-cpu.png"))?;
    frame.save_png(dir.join("showcase-gpu.png"))?;
    let mut diff = 0usize;
    let mut rgb = 0u64;
    let mut coverage = 0usize;
    for (a, b) in cpu.pixels.iter().zip(&frame.pixels) {
        let ds = [
            a.color[0].abs_diff(b.color[0]),
            a.color[1].abs_diff(b.color[1]),
            a.color[2].abs_diff(b.color[2]),
        ];
        diff += usize::from(ds.iter().any(|&x| x != 0));
        rgb += ds.iter().map(|&x| x as u64).sum::<u64>();
        coverage += usize::from((a.depth < 1.) != (b.depth < 1.));
    }
    println!("adapter={}\ncpu_hash={}\ngpu_hash={}\ncolor_diff_pixels={diff}\nrgb_sum={rgb}\ncoverage_diff={coverage}",gpu.adapter_info,cpu.hash(),frame.hash());
    Ok(())
}
