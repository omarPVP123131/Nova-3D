//! Render independently selected objects and nearby source triangles at one pixel.
#[cfg(feature = "gpu")]
#[path = "cobertura_experimental/mod.rs"]
mod model;
#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("requires --features gpu");
}
#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use nova3d::{
        fog::FogSettings, gpu_backend::GpuBackend, retro_style::RetroSettings, Framebuffer, Scene,
        SoftwareBackend,
    };
    use std::collections::BTreeSet;
    let (s, cam) = nova3d::showcase::showcase_scene(4. / 3.);
    let cpu = SoftwareBackend::new(256, 192);
    let gpu = GpuBackend::new(256, 192).map_err(std::io::Error::other)?;
    let x = 82usize;
    let y = 71usize;
    let pix = |f: &Framebuffer| {
        let p = &f.pixels[y * 256 + x];
        format!(
            "depth={:.9} rgb={:?} covered={}",
            p.depth,
            p.color,
            p.depth < 1.
        )
    };
    let cr = |s: &Scene| {
        cpu.render_scene_with_effects(s, &cam, RetroSettings::default(), FogSettings::default())
    };
    let gr = |s: &Scene| {
        gpu.render_effects_with_depth(s, &cam, RetroSettings::default(), FogSettings::default())
            .unwrap()
    };
    println!(
        "adapter={}\nfull CPU {}\nfull GPU {}",
        gpu.adapter_info,
        pix(&cr(&s)),
        pix(&gr(&s))
    );
    let mut q = Vec::new();
    let mut candidates = BTreeSet::new();
    for (oid, o) in s.objects.iter().enumerate() {
        let mut one = Scene::new();
        one.background = s.background;
        one.lights = s.lights.clone();
        one.objects.push(o.clone());
        println!("OBJECT {oid} CPU {} GPU {}", pix(&cr(&one)), pix(&gr(&one)));
        let ts = model::project_object(o, &cam, 256, 192, oid, false);
        let tq = model::project_object(o, &cam, 256, 192, oid, true);
        q.extend(tq.iter().copied());
        for t in ts.iter().chain(tq.iter()) {
            let minx = t.p.iter().map(|p| p.0).fold(f64::INFINITY, f64::min);
            let maxx = t.p.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max);
            let miny = t.p.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
            let maxy = t.p.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max);
            if x as f64 + 0.5 >= minx - 0.01
                && x as f64 + 0.5 <= maxx + 0.01
                && y as f64 + 0.5 >= miny - 0.01
                && y as f64 + 0.5 <= maxy + 0.01
            {
                candidates.insert((oid, t.triangle));
            }
        }
    }
    println!("quantized model winner {:?}", model::winner(&q, x, y));
    for (oid, tid) in candidates {
        let mut o = s.objects[oid].clone();
        o.mesh.indices = o.mesh.indices[tid * 3..tid * 3 + 3].to_vec();
        let mut one = Scene::new();
        one.background = s.background;
        one.lights = s.lights.clone();
        one.objects.push(o.clone());
        let c = cr(&one);
        let g = gr(&one);
        if c.pixels[y * 256 + x].depth < 1. || g.pixels[y * 256 + x].depth < 1. {
            println!(
                "TRI object={oid} triangle={tid} CPU {} GPU {}",
                pix(&c),
                pix(&g)
            );
            for quant in [false, true] {
                for t in model::project_object(&o, &cam, 256, 192, oid, quant) {
                    println!(
                        "  quant={quant} screen={:?} depths={:?} sample={:?}",
                        t.p,
                        t.d,
                        t.sample(x, y)
                    );
                }
            }
        }
    }
    Ok(())
}
