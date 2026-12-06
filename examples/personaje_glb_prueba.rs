//! Diagnostic render of one GLB: base-colour approximation only, not a full PBR importer.
#[cfg(feature = "animated-gltf")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use nova3d::{
        animated_gltf::parse_glb,
        color::Color,
        light::Light,
        material::Material,
        math::Vec3,
        scene::{Object, Scene},
        Camera, Renderer, Texture,
    };
    use std::path::Path;
    let path = std::env::args().nth(1).ok_or("GLB path required")?;
    let out = std::env::args().nth(2).ok_or("output folder required")?;
    let gpu = std::env::args().any(|a| a == "--gpu");
    std::fs::create_dir_all(&out)?;
    let bytes = std::fs::read(&path)?;
    let asset = parse_glb(&bytes)?;
    let doc = gltf::Gltf::from_slice(&bytes)?;
    let bin = doc.blob.as_deref().ok_or("missing BIN")?;
    let mut materials = Vec::new();
    for m in doc.materials() {
        let p = m.pbr_metallic_roughness();
        let c = p.base_color_factor();
        let mut mat = Material::matte(Color::new(c[0], c[1], c[2], c[3]));
        if let Some(t) = p.base_color_texture() {
            if t.tex_coord() != 0 {
                return Err("unsupported UV set".into());
            }
            match t.texture().source().source() {
                gltf::image::Source::View { view, .. } => {
                    let data = bin
                        .get(view.offset()..view.offset() + view.length())
                        .ok_or("image out of range")?;
                    let img = image::load_from_memory(data)?.to_rgba8();
                    let (w, h) = img.dimensions();
                    let pixels = img
                        .into_raw()
                        .chunks_exact(4)
                        .map(|p| [p[0], p[1], p[2], p[3]])
                        .collect();
                    mat.diffuse_texture = Some(Texture::new(w, h, pixels));
                }
                _ => return Err("external images not supported".into()),
            }
        }
        materials.push(mat);
    }
    let ci = asset
        .clips
        .iter()
        .position(|c| c.name == "Experimental_Walk_Loop")
        .ok_or("missing clip")?;
    let clip = &asset.clips[ci];
    let camera = Camera::orthographic(
        Vec3::new(2.35, 2.05, 4.8),
        Vec3::new(0., 0.98, 0.),
        1.2,
        1.2,
        0.1,
        20.,
    );
    #[cfg(feature = "gpu")]
    let backend = if gpu {
        let b = nova3d::gpu_backend::GpuBackend::new(320, 320)?;
        println!("GPU adapter: {}", b.adapter_info);
        Some(b)
    } else {
        None
    };
    #[cfg(not(feature = "gpu"))]
    if gpu {
        return Err("recompile with gpu feature".into());
    }
    let renderer = Renderer::new(320, 320);
    let frames = if gpu { 4 } else { 16 };
    for i in 0..frames {
        let t = clip.duration * i as f32 / frames as f32;
        let worlds = asset.sample_worlds(ci, t)?;
        let mut scene = Scene::new();
        scene.background = Color::rgb(0.12, 0.13, 0.14);
        scene.add_light(Light::ambient(Color::WHITE, 0.55));
        scene.add_light(Light::directional(
            Vec3::new(-0.4, -1., -0.6),
            Color::WHITE,
            0.85,
        ));
        for (j, p) in asset.primitives.iter().enumerate() {
            let mut mesh = asset.mesh(j, &worlds)?;
            for v in &mut mesh.vertices {
                v.uv.y = 1. - v.uv.y;
            }
            let mat = p
                .material
                .and_then(|id| materials.get(id))
                .cloned()
                .unwrap_or_else(|| Material::matte(Color::WHITE));
            scene.add_object(Object::new(mesh, mat).with_matrix(worlds[p.node]));
        }
        #[cfg(feature = "gpu")]
        let fb = if let Some(b) = &backend {
            b.render_to_framebuffer(&scene, &camera)
        } else {
            renderer.render(&scene, &camera)
        };
        #[cfg(not(feature = "gpu"))]
        let fb = renderer.render(&scene, &camera);
        let fname = format!("{}_{i:02}.png", if gpu { "gpu" } else { "cpu" });
        fb.save_png(Path::new(&out).join(fname))?;
        println!(
            "frame={i} time={t:.4} objects={} triangles={}",
            scene.objects.len(),
            scene.triangle_count()
        );
    }
    Ok(())
}
#[cfg(not(feature = "animated-gltf"))]
fn main() {
    eprintln!("Requiere --features animated-gltf");
}
