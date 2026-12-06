//! Experimental IK contact test in a single 3D scene. Book geometry reproduces
//! the game's curved surfaces but is not the running pause menu.
#[cfg(feature = "animated-gltf")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use nova3d::{
        animated_gltf::parse_glb,
        animation_pose::apply_two_bone_ik,
        color::Color,
        light::Light,
        material::Material,
        math::{Mat4, Quat, Vec2, Vec3},
        mesh::{Mesh, Vertex},
        scene::{Object, Scene},
        Camera, Renderer, Texture,
    };
    use std::path::Path;
    let path = std::env::args().nth(1).ok_or("GLB path required")?;
    let out = std::env::args().nth(2).ok_or("output folder required")?;
    let gpu = std::env::args().any(|a| a == "--gpu");
    let close = std::env::args().any(|a| a == "--close");
    let page_left = std::env::args()
        .find_map(|a| a.strip_prefix("--left-page=").map(str::to_owned))
        .ok_or("--left-page required")?;
    let page_right = std::env::args()
        .find_map(|a| a.strip_prefix("--right-page=").map(str::to_owned))
        .ok_or("--right-page required")?;
    let first_person = std::env::args().any(|a| a == "--first-person");
    let geometry = std::env::args().any(|a| a == "--geometry");
    let scalar = |name: &str, default: f32| -> Result<f32, Box<dyn std::error::Error>> {
        let value = std::env::args().find_map(|a| a.strip_prefix(name).map(str::to_owned));
        let v = match value {
            Some(v) => v.parse::<f32>()?,
            None => default,
        };
        if !v.is_finite() {
            return Err("nonfinite diagnostic parameter".into());
        }
        Ok(v)
    };
    let grip_x = scalar("--grip-x=", 0.3295)?;
    let grip_y = scalar("--grip-y=", 1.18)?;
    let grip_z = scalar("--grip-z=", 0.184)?;
    let clearance = scalar("--clearance=", 0.10)?;
    let thumb_curl = scalar("--thumb-curl=", 10.)?;
    let thumb_bend = scalar("--thumb-bend=", 0.)?;
    let thumb_spread = scalar("--thumb-spread=", 0.)?;
    let thumb_lift = scalar("--thumb-lift=", 20.)?;
    let opposite_thumb_curl = scalar("--opposite-thumb-curl=", 20.)?;
    let opposite_thumb_lift = scalar("--opposite-thumb-lift=", 15.)?;
    let finger_curl = scalar("--finger-curl=", 30.)?;
    let middle_curl = scalar("--middle-curl=", finger_curl)?;
    let ring_curl = scalar("--ring-curl=", finger_curl)?;
    let pinky_curl = scalar("--pinky-curl=", finger_curl)?;
    let opposite_offset = scalar("--opposite-offset=", -0.0018)?;
    // Opt-in OBJ export for exact triangle intersection tests in the
    // diagnostic. It does not alter rendered geometry or game assets.
    fn obj(path: &Path, parts: &[(Mesh, Mat4)]) -> Result<(), Box<dyn std::error::Error>> {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(path)?);
        let mut offset = 1;
        for (mesh, matrix) in parts {
            for v in &mesh.vertices {
                let p = matrix.transform_point(v.position);
                writeln!(f, "v {} {} {}", p.x, p.y, p.z)?;
            }
            for t in mesh.indices.chunks_exact(3) {
                writeln!(f, "f {} {} {}", t[0] + offset, t[1] + offset, t[2] + offset)?;
            }
            offset += mesh.vertices.len() as u32;
        }
        Ok(())
    }

    let texture = |path: &str| -> Result<Texture, Box<dyn std::error::Error>> {
        let img = image::open(path)?.to_rgba8();
        let (w, h) = img.dimensions();
        Ok(Texture::new(
            w,
            h,
            img.into_raw()
                .chunks_exact(4)
                .map(|p| [p[0], p[1], p[2], p[3]])
                .collect(),
        ))
    };
    let pages = [texture(&page_left)?, texture(&page_right)?];
    // Exact page curvature from the game prototype, converted from its camera
    // coordinates to the diagnostic character's glTF world coordinates.
    fn surface(x0: f32, x1: f32, depth: f32, shift: f32) -> Mesh {
        const NX: usize = 12;
        const NY: usize = 6;
        let mut verts = Vec::new();
        let mut ids = Vec::new();
        for j in 0..=NY {
            for i in 0..=NX {
                let u = i as f32 / NX as f32;
                let t = j as f32 / NY as f32;
                let x = x0 + (x1 - x0) * u;
                let edge = (x.abs() / 0.67).clamp(0., 1.);
                let y =
                    (0.43 - 0.045 * edge) + ((-0.43 + 0.025 * edge) - (0.43 - 0.045 * edge)) * t;
                let z = -1.05 - y * 0.34 - 0.055 * (1. - edge).powi(2) + depth;
                let yy = if depth < -0.05 { y * 1.075 } else { y };
                verts.push(Vertex::new(
                    Vec3::new(-x * 0.32, 1.30 + (yy + shift) * 0.32, -z * 0.32),
                    Vec3::new(0., 0.22, -0.975).normalize(),
                    Vec2::new(u, 1. - t),
                ));
            }
        }
        for j in 0..NY {
            for i in 0..NX {
                let a = (j * (NX + 1) + i) as u32;
                let b = a + (NX + 1) as u32;
                ids.extend_from_slice(&[a, b, a + 1, a + 1, b, b + 1]);
            }
        }
        Mesh::new(verts, ids)
    }
    fn book(scene: &mut Scene, pages: &[Texture; 2], shift: f32) {
        for (x0, x1, dep, col) in [
            (-0.75, 0.75, -0.065, Color::rgb(0.10, 0.075, 0.054)),
            (-0.68, -0.013, -0.028, Color::rgb(0.50, 0.44, 0.34)),
            (0.013, 0.68, -0.028, Color::rgb(0.50, 0.44, 0.34)),
        ] {
            scene.add_object(Object::new(
                surface(x0, x1, dep, shift),
                Material::matte(col),
            ));
        }
        for (x0, x1, tex) in [(-0.66, -0.018, &pages[0]), (0.018, 0.66, &pages[1])] {
            scene.add_object(Object::new(
                surface(x0, x1, 0., shift),
                Material::textured(tex.clone()),
            ));
        }
    }
    let clip_name = std::env::args()
        .find_map(|a| a.strip_prefix("--clip=").map(str::to_owned))
        .unwrap_or_else(|| "Experimental_Walk_Loop".into());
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
    let camera = if first_person {
        let mut c = Camera::new(
            Vec3::new(0., 1.62, 0.02),
            Vec3::new(0., 1.29, 0.34),
            70f32.to_radians(),
            1.0,
        );
        c.near = 0.04;
        c.far = 10.;
        c
    } else {
        Camera::orthographic(
            Vec3::new(2.35, 2.05, 4.8),
            Vec3::new(0., 1.23, 0.),
            0.68,
            0.68,
            0.1,
            20.,
        )
    };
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
    let frames: usize =
        match std::env::args().find_map(|a| a.strip_prefix("--samples=").map(str::to_owned)) {
            Some(v) => v.parse()?,
            None => {
                if gpu {
                    8
                } else {
                    29
                }
            }
        };
    if !(2..=240).contains(&frames) {
        return Err("samples must be between 2 and 240".into());
    }
    let parents: Vec<_> = asset.nodes.iter().map(|n| n.parent).collect();
    let find = |i: usize| -> Result<usize, Box<dyn std::error::Error>> {
        let name = format!("Bone.{i:03}_base_soldier1");
        Ok(asset
            .nodes
            .iter()
            .position(|n| n.name == name)
            .ok_or("arm bone missing")?)
    };
    let chains = [
        (find(13)?, find(14)?, find(15)?, find(32)?, 1.),
        (find(36)?, find(37)?, find(38)?, find(55)?, -1.),
    ];
    for i in 0..frames {
        let phase = i as f32 / (frames - 1) as f32;
        let t = clip.duration * phase;
        let mut worlds = asset.sample_worlds(ci, t)?;
        // Open over one second, hold, then close; wrist targets interpolate
        // from the underlying animated pose. This is not yet a grip solver.
        let raw = (phase * 4.).min((1. - phase) * 4.).clamp(0., 1.);
        let reveal = raw * raw * (3. - 2. * raw);
        let shift = -(1. - reveal) * (1. - reveal);
        for &(root, mid, end, fingertip, sign) in &chains {
            let start = worlds[end].transform_point(Vec3::ZERO);
            // Move outward during the transition to avoid cutting across the book.
            // This is a fixed heuristic, not continuous collision detection.
            let target = Vec3::new(
                sign * (grip_x
                    + if sign < 0. { opposite_offset } else { 0. }
                    + clearance * 4. * reveal * (1. - reveal)),
                grip_y + shift * 0.32,
                grip_z,
            );
            let blended = start * (1. - reveal) + target * reveal;
            let current_elbow = worlds[mid].transform_point(Vec3::ZERO);
            let desired_pole = Vec3::new(sign * 0.6, 0.96, 0.18);
            let pole = current_elbow * (1. - reveal) + desired_pole * reveal;
            let sol = apply_two_bone_ik(&parents, &mut worlds, root, mid, end, blended, pole)?;
            let actual = worlds[end].transform_point(Vec3::ZERO);
            // Aim wrist-to-fingers predominantly forward, rather than upward.
            // This does not solve palm twist, contact or a constrained grasp.
            let finger = worlds[fingertip].transform_point(Vec3::ZERO);
            let from = (finger - actual).normalize();
            let desired = Vec3::new(-sign * 0.12, 0.16, 0.98).normalize();
            let axis = from.cross(desired);
            let axis_len = axis.length();
            if axis_len > 1e-6 {
                let angle = from.dot(desired).clamp(-1., 1.).acos() * reveal;
                let rot = Mat4::translation(actual)
                    .mul_mat(&Quat::from_axis_angle(axis * (1. / axis_len), angle).to_mat4())
                    .mul_mat(&Mat4::translation(-actual));
                let mut subtree = vec![false; parents.len()];
                for k in 0..parents.len() {
                    subtree[k] = k == end || parents[k].is_some_and(|p| subtree[p]);
                    if subtree[k] {
                        worlds[k] = rot.mul_mat(&worlds[k]);
                    }
                }
            }
            // Rotate each hand around the view direction at the wrist: the
            // right-hand image turns clockwise and the left counter-clockwise.
            // Wrist positions stay fixed; the outward roll follows the reveal.
            let before_roll = (worlds[fingertip].transform_point(Vec3::ZERO) - actual).normalize();
            let view_forward = Vec3::new(0., -0.33, 0.32).normalize();
            let roll_rotation =
                Quat::from_axis_angle(view_forward, -sign * 25f32.to_radians() * reveal).to_mat4();
            let roll = Mat4::translation(actual)
                .mul_mat(&roll_rotation)
                .mul_mat(&Mat4::translation(-actual));
            let mut subtree = vec![false; parents.len()];
            for k in 0..parents.len() {
                subtree[k] = k == end || parents[k].is_some_and(|p| subtree[p]);
                if subtree[k] {
                    worlds[k] = roll.mul_mat(&worlds[k]);
                }
            }
            let finger_axis = (worlds[fingertip].transform_point(Vec3::ZERO) - actual).normalize();
            let outward_delta = sign * (finger_axis.x - before_roll.x);
            let alignment = finger_axis.dot(roll_rotation.transform_dir(desired).normalize());
            if reveal > 0.999 && outward_delta <= 0.0 {
                return Err("hand did not rotate outwards".into());
            }
            if reveal > 0.999 && alignment < 0.999 {
                return Err("finger direction did not reach forward target".into());
            }
            // Additional thumb swing, independent of the side-mirrored curl.
            let thumb = find(if sign > 0. { 16 } else { 39 })?;
            let pivot = worlds[thumb].transform_point(Vec3::ZERO);
            let swing = Mat4::translation(pivot)
                .mul_mat(
                    &Quat::from_axis_angle(
                        Vec3::new(1., 0., 0.),
                        (if sign > 0. {
                            thumb_lift
                        } else {
                            opposite_thumb_lift
                        })
                        .to_radians()
                            * reveal,
                    )
                    .to_mat4(),
                )
                .mul_mat(&Mat4::translation(-pivot));
            let mut subtree = vec![false; parents.len()];
            for k in 0..parents.len() {
                subtree[k] = k == thumb || parents[k].is_some_and(|p| subtree[p]);
                if subtree[k] {
                    worlds[k] = swing.mul_mat(&worlds[k]);
                }
            }
            let spread = Mat4::translation(pivot)
                .mul_mat(
                    &Quat::from_axis_angle(
                        Vec3::new(0., 0., 1.),
                        sign * thumb_spread.to_radians() * reveal,
                    )
                    .to_mat4(),
                )
                .mul_mat(&Mat4::translation(-pivot));
            for k in 0..parents.len() {
                if subtree[k] {
                    worlds[k] = spread.mul_mat(&worlds[k]);
                }
            }
            // Experimental articulated finger posing around their own pivots.
            // sign-dependent directions bring fingers toward the notebook edge.
            for (bone, degrees) in if sign > 0. {
                vec![
                    (16, thumb_curl),
                    (17, thumb_bend),
                    (19, finger_curl),
                    (20, middle_curl),
                    (21, ring_curl),
                    (22, pinky_curl),
                ]
            } else {
                vec![
                    (39, opposite_thumb_curl),
                    (40, thumb_bend),
                    (42, finger_curl),
                    (43, middle_curl),
                    (44, ring_curl),
                    (45, pinky_curl),
                ]
            } {
                let joint = find(bone)?;
                let pivot = worlds[joint].transform_point(Vec3::ZERO);
                let turn = Mat4::translation(pivot)
                    .mul_mat(
                        &Quat::from_axis_angle(
                            Vec3::new(0., 1., 0.),
                            -sign * degrees.to_radians() * reveal,
                        )
                        .to_mat4(),
                    )
                    .mul_mat(&Mat4::translation(-pivot));
                let mut subtree = vec![false; parents.len()];
                for k in 0..parents.len() {
                    subtree[k] = k == joint || parents[k].is_some_and(|p| subtree[p]);
                    if subtree[k] {
                        worlds[k] = turn.mul_mat(&worlds[k]);
                    }
                }
            }
            println!(
                "ik frame={i} side={sign} target_error={} clamped={} reveal={reveal} finger_forward={} alignment={alignment} outward_delta={outward_delta}",
                (actual - blended).length(),
                sol.clamped,
                finger_axis.z,
            );
        }
        if std::env::args().any(|a| a == "--bones") && i == frames / 2 {
            for k in [
                15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 38,
                39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57,
            ] {
                let p = worlds[find(k)?].transform_point(Vec3::ZERO);
                println!("bone {k} {} {} {}", p.x, p.y, p.z);
            }
        }
        let mut scene = Scene::new();
        scene.background = Color::rgb(0.12, 0.13, 0.14);
        scene.add_light(Light::ambient(Color::WHITE, 0.55));
        scene.add_light(Light::directional(
            Vec3::new(-0.4, -1., -0.6),
            Color::WHITE,
            0.85,
        ));
        book(&mut scene, &pages, shift);
        if geometry {
            let pieces = [
                (-0.75, 0.75, -0.065),
                (-0.68, -0.013, -0.028),
                (0.013, 0.68, -0.028),
                (-0.66, -0.018, 0.),
                (0.018, 0.66, 0.),
            ];
            let geo: Vec<_> = pieces
                .iter()
                .map(|&(a, b, c)| (surface(a, b, c, shift), Mat4::identity()))
                .collect();
            obj(&Path::new(&out).join(format!("libreta_{i:02}.obj")), &geo)?;
        }
        let mut hand_geometry = Vec::new();
        for (j, p) in asset.primitives.iter().enumerate() {
            if first_person {
                let n = &asset.nodes[p.node].name;
                if !n.starts_with("pol hand") && !n.starts_with("pol jaket") {
                    continue;
                }
            }
            let mut mesh = asset.mesh(j, &worlds)?;
            if geometry && asset.nodes[p.node].name.starts_with("pol hand") {
                hand_geometry.push((mesh.clone(), worlds[p.node]));
            }
            // Only retain jacket triangles weighted to forearms in this diagnostic
            // view. This is NOT production first-person geometry; its cut is open.
            if first_person && asset.nodes[p.node].name.starts_with("pol jaket") {
                let skin = &asset.skins[p.skin.ok_or("jacket has no skin")?];
                let forearms = [find(14)?, find(37)?];
                let mut below = vec![false; parents.len()];
                for k in 0..parents.len() {
                    below[k] =
                        forearms.contains(&k) || parents[k].is_some_and(|parent| below[parent]);
                }
                let keep: Vec<bool> = p
                    .influences
                    .iter()
                    .map(|w| {
                        w.joints
                            .iter()
                            .zip(w.weights)
                            .filter(|(j, _)| below[skin.joints[**j]])
                            .map(|(_, w)| w)
                            .sum::<f32>()
                            >= 0.5
                    })
                    .collect();
                mesh.indices = mesh
                    .indices
                    .chunks_exact(3)
                    .filter(|t| t.iter().all(|i| keep[*i as usize]))
                    .flat_map(|t| t.iter().copied())
                    .collect();
            }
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
        if geometry {
            if hand_geometry.is_empty() {
                return Err("hand geometry missing".into());
            }
            obj(
                &Path::new(&out).join(format!("manos_{i:02}.obj")),
                &hand_geometry,
            )?;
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
