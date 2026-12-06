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
    let close = std::env::args().any(|a| a == "--close");
    let clip_name = std::env::args()
        .find_map(|a| a.strip_prefix("--clip=").map(str::to_owned))
        .unwrap_or_else(|| "Experimental_Walk_Loop".into());
    let blend_to = std::env::args().find_map(|a| a.strip_prefix("--blend-to=").map(str::to_owned));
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
        .position(|c| c.name == clip_name)
        .ok_or("missing clip")?;
    let clip = &asset.clips[ci];
    let target_clip = match &blend_to {
        Some(name) => Some(
            asset
                .clips
                .iter()
                .position(|c| &c.name == name)
                .ok_or("blend target clip missing")?,
        ),
        None => None,
    };
    let camera = Camera::orthographic(
        Vec3::new(2.35, 2.05, 4.8),
        Vec3::new(0., if close { 1.23 } else { 0.98 }, 0.),
        if close { 0.68 } else { 1.2 },
        if close { 0.68 } else { 1.2 },
        0.1,
        20.,
    );
    let resolution = if close { 480 } else { 320 };
    println!("clip={clip_name} size={resolution}x{resolution} close={close}");
    #[cfg(feature = "gpu")]
    let backend = if gpu {
        let b = nova3d::gpu_backend::GpuBackend::new(resolution, resolution)?;
        println!("GPU adapter: {}", b.adapter_info);
        Some(b)
    } else {
        None
    };
    #[cfg(not(feature = "gpu"))]
    if gpu {
        return Err("recompile with gpu feature".into());
    }
    let renderer = Renderer::new(resolution, resolution);
    let frames = if target_clip.is_some() {
        if gpu {
            8
        } else {
            48
        }
    } else if gpu {
        4
    } else {
        16
    };
    for i in 0..frames {
        let t = if target_clip.is_some() {
            4.0 * i as f32 / frames as f32
        } else {
            clip.duration * i as f32 / frames as f32
        };
        let worlds = if let Some(target) = target_clip {
            // Fixed diagnostic timeline: hold idle for one second, blend over
            // 0.75 seconds, then walk. This is NOT a game state machine.
            let linear = ((t - 1.0) / 0.75).clamp(0.0, 1.0);
            let weight = linear * linear * (3.0 - 2.0 * linear);
            let first_t = t.rem_euclid(clip.duration.max(1e-6));
            let second_t = (t - 1.0)
                .max(0.0)
                .rem_euclid(asset.clips[target].duration.max(1e-6));
            asset.blended_worlds(ci, first_t, target, second_t, weight)?
        } else {
            asset.sample_worlds(ci, t)?
        };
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
