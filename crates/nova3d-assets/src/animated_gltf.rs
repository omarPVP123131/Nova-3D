//! Experimental, deliberately limited GLB animation/geometry loader.
//! Embedded binary buffer only; no material/image decoding or renderer integration.
//! Rejects unsupported cases instead of silently displaying a wrong model.
use crate::animation_pose::{self, Interpolation, Key, LocalPose, NodeChannels, Track};
use gltf::{animation::util::ReadOutputs, buffer::Source, mesh::Mode, scene::Transform};
use nova3d_math::{Mat4, Quat, Vec3};

#[derive(Clone, Debug)]
pub struct Node {
    pub name: String,
    pub parent: Option<usize>,
    pub local: LocalPose,
}
#[derive(Clone, Debug)]
pub struct Skin {
    pub joints: Vec<usize>,
    pub inverse_bind: Vec<Mat4>,
}
#[derive(Clone, Debug)]
pub struct Influence {
    pub joints: [usize; 4],
    pub weights: [f32; 4],
}
#[derive(Clone, Debug)]
pub struct Primitive {
    pub node: usize,
    pub skin: Option<usize>,
    pub material: Option<usize>,
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub uvs: Vec<[f32; 2]>,
    pub indices: Vec<u32>,
    pub influences: Vec<Influence>,
}
#[derive(Clone, Debug)]
pub struct Clip {
    pub name: String,
    pub duration: f32,
    pub channels: Vec<NodeChannels>,
}
#[derive(Clone, Debug)]
pub struct Asset {
    pub nodes: Vec<Node>,
    pub skins: Vec<Skin>,
    pub primitives: Vec<Primitive>,
    pub clips: Vec<Clip>,
}
fn vec3(v: [f32; 3]) -> Vec3 {
    Vec3::new(v[0], v[1], v[2])
}
fn mat(v: [[f32; 4]; 4]) -> Mat4 {
    let mut m = [0.; 16];
    for c in 0..4 {
        for r in 0..4 {
            m[r * 4 + c] = v[c][r];
        }
    }
    Mat4 { m }
}
fn valid_vec(v: Vec3) -> bool {
    v.x.is_finite() && v.y.is_finite() && v.z.is_finite()
}
fn order_visit(
    i: usize,
    parents: &[Option<usize>],
    state: &mut [u8],
    order: &mut Vec<usize>,
) -> Result<(), String> {
    if state[i] == 2 {
        return Ok(());
    }
    if state[i] == 1 {
        return Err("node hierarchy cycle".into());
    }
    state[i] = 1;
    if let Some(p) = parents[i] {
        order_visit(p, parents, state, order)?;
    }
    state[i] = 2;
    order.push(i);
    Ok(())
}
/// Parse an embedded `.glb`; never loads external files or network resources.
pub fn parse_glb(bytes: &[u8]) -> Result<Asset, String> {
    let doc = gltf::Gltf::from_slice(bytes).map_err(|e| format!("GLB: {e}"))?;
    let bin = doc
        .blob
        .as_deref()
        .ok_or("GLB missing embedded binary buffer")?;
    for b in doc.buffers() {
        if !matches!(b.source(), Source::Bin) || b.index() != 0 || b.length() > bin.len() {
            return Err("external or invalid buffer not supported".into());
        }
    }
    if doc.extensions_required().next().is_some() {
        return Err("required glTF extensions unsupported".into());
    }
    let nodes: Vec<_> = doc.nodes().collect();
    let mut parents = vec![None; nodes.len()];
    for node in &nodes {
        for child in node.children() {
            if parents[child.index()].replace(node.index()).is_some() {
                return Err("node with multiple parents".into());
            }
        }
    }
    let mut order = Vec::new();
    let mut state = vec![0; nodes.len()];
    for i in 0..nodes.len() {
        order_visit(i, &parents, &mut state, &mut order)?;
    }
    let mut remap = vec![0; nodes.len()];
    for (new, &old) in order.iter().enumerate() {
        remap[old] = new;
    }
    let mut out_nodes = Vec::new();
    for &old in &order {
        let node = &nodes[old];
        let (translation, rotation, scale) = match node.transform() {
            Transform::Decomposed {
                translation,
                rotation,
                scale,
            } => (translation, rotation, scale),
            Transform::Matrix { .. } => {
                return Err("matrix node transforms unsupported; decompose explicitly".into())
            }
        };
        out_nodes.push(Node {
            name: node.name().unwrap_or("").to_owned(),
            parent: parents[old].map(|p| remap[p]),
            local: LocalPose {
                translation: vec3(translation),
                rotation: Quat {
                    x: rotation[0],
                    y: rotation[1],
                    z: rotation[2],
                    w: rotation[3],
                },
                scale: vec3(scale),
            },
        });
    }
    let read_buffer = |b: gltf::Buffer<'_>| {
        if b.index() == 0 && matches!(b.source(), Source::Bin) {
            Some(bin)
        } else {
            None
        }
    };
    let mut skins = Vec::new();
    for skin in doc.skins() {
        let joints: Vec<_> = skin.joints().map(|n| remap[n.index()]).collect();
        let inv: Vec<_> = skin
            .reader(read_buffer)
            .read_inverse_bind_matrices()
            .map(|r| r.map(mat).collect())
            .unwrap_or_else(|| vec![Mat4::identity(); joints.len()]);
        if inv.len() != joints.len()
            || joints.is_empty()
            || inv.iter().any(|x| x.m.iter().any(|v| !v.is_finite()))
        {
            return Err("invalid inverse bind matrices".into());
        }
        skins.push(Skin {
            joints,
            inverse_bind: inv,
        });
    }
    // Only objects in selected scene are rendered, but retain all hierarchy nodes for joints.
    let scene = doc
        .default_scene()
        .or_else(|| doc.scenes().next())
        .ok_or("no scene")?;
    let mut active = vec![false; nodes.len()];
    let mut stack: Vec<_> = scene.nodes().collect();
    while let Some(node) = stack.pop() {
        if active[node.index()] {
            continue;
        }
        active[node.index()] = true;
        stack.extend(node.children());
    }
    let mut primitives = Vec::new();
    for node in &nodes {
        if !active[node.index()] {
            continue;
        }
        let Some(mesh) = node.mesh() else { continue };
        let skin = node.skin().map(|s| s.index());
        for primitive in mesh.primitives() {
            if primitive.morph_targets().next().is_some() {
                return Err("morph targets unsupported".into());
            }
            if primitive.mode() != Mode::Triangles {
                return Err("only triangles supported".into());
            }
            if primitive.get(&gltf::Semantic::Joints(1)).is_some()
                || primitive.get(&gltf::Semantic::Weights(1)).is_some()
            {
                return Err("more than four influences unsupported".into());
            }
            let r = primitive.reader(read_buffer);
            let positions: Vec<_> = r
                .read_positions()
                .ok_or("positions missing")?
                .map(vec3)
                .collect();
            if positions.is_empty() || positions.iter().any(|&p| !valid_vec(p)) {
                return Err("invalid positions".into());
            }
            let normals: Vec<_> = r
                .read_normals()
                .ok_or("normals missing")?
                .map(vec3)
                .collect();
            let uvs: Vec<_> = r
                .read_tex_coords(0)
                .ok_or("TEXCOORD_0 missing")?
                .into_f32()
                .collect();
            if normals.len() != positions.len()
                || uvs.len() != positions.len()
                || normals.iter().any(|&v| !valid_vec(v))
                || uvs.iter().flatten().any(|x| !x.is_finite())
            {
                return Err("invalid normals or UVs".into());
            }
            let indices: Vec<_> = r
                .read_indices()
                .map(|x| x.into_u32().collect())
                .unwrap_or_else(|| (0..positions.len() as u32).collect());
            if indices.len() % 3 != 0 || indices.iter().any(|&i| i as usize >= positions.len()) {
                return Err("invalid triangle indices".into());
            }
            let influences = match (skin, r.read_joints(0), r.read_weights(0)) {
                (None, None, None) => Vec::new(),
                (Some(s), Some(j), Some(w)) => {
                    let js: Vec<_> = j.into_u16().collect();
                    let ws: Vec<_> = w.into_f32().collect();
                    if js.len() != positions.len() || ws.len() != positions.len() {
                        return Err("invalid influence count".into());
                    }
                    let mut a = Vec::new();
                    for (j, w) in js.into_iter().zip(ws) {
                        let j = j.map(|x| x as usize);
                        let sum: f32 = w.iter().sum();
                        if w.iter().any(|x| !x.is_finite() || *x < 0.)
                            || !sum.is_finite()
                            || sum <= 1e-8
                            || j.iter()
                                .zip(w)
                                .any(|(&id, v)| v > 0. && id >= skins[s].joints.len())
                        {
                            return Err("invalid skin weights or joint".into());
                        }
                        a.push(Influence {
                            joints: j,
                            weights: w,
                        });
                    }
                    a
                }
                _ => return Err("skin and joint/weight attributes mismatch".into()),
            };
            primitives.push(Primitive {
                node: remap[node.index()],
                skin,
                material: primitive.material().index(),
                positions,
                normals,
                uvs,
                indices,
                influences,
            });
        }
    }
    let mut clips = Vec::new();
    for anim in doc.animations() {
        let mut channels = vec![NodeChannels::default(); nodes.len()];
        let mut duration = 0f32;
        for ch in anim.channels() {
            let node = remap[ch.target().node().index()];
            let interp = match ch.sampler().interpolation() {
                gltf::animation::Interpolation::Linear => Interpolation::Linear,
                gltf::animation::Interpolation::Step => Interpolation::Step,
                _ => return Err("CUBICSPLINE unsupported".into()),
            };
            let reader = ch.reader(read_buffer);
            let times: Vec<_> = reader
                .read_inputs()
                .ok_or("missing animation inputs")?
                .collect();
            if times.is_empty()
                || times.iter().any(|t| !t.is_finite() || *t < 0.)
                || times.windows(2).any(|x| x[0] >= x[1])
            {
                return Err("invalid animation key times".into());
            }
            duration = duration.max(*times.last().unwrap());
            let outputs = reader.read_outputs().ok_or("missing animation outputs")?;
            match outputs {
                ReadOutputs::Translations(v) => {
                    if channels[node].translation.is_some() {
                        return Err("duplicate translation channel".into());
                    }
                    let vals: Vec<_> = v.map(vec3).collect();
                    if vals.len() != times.len() {
                        return Err("key count mismatch".into());
                    }
                    channels[node].translation = Some(Track {
                        keys: times
                            .iter()
                            .copied()
                            .zip(vals)
                            .map(|(time, value)| Key { time, value })
                            .collect(),
                        interpolation: interp,
                    });
                }
                ReadOutputs::Scales(v) => {
                    if channels[node].scale.is_some() {
                        return Err("duplicate scale channel".into());
                    }
                    let vals: Vec<_> = v.map(vec3).collect();
                    if vals.len() != times.len() {
                        return Err("key count mismatch".into());
                    }
                    channels[node].scale = Some(Track {
                        keys: times
                            .iter()
                            .copied()
                            .zip(vals)
                            .map(|(time, value)| Key { time, value })
                            .collect(),
                        interpolation: interp,
                    });
                }
                ReadOutputs::Rotations(v) => {
                    if channels[node].rotation.is_some() {
                        return Err("duplicate rotation channel".into());
                    }
                    let vals: Vec<_> = v
                        .into_f32()
                        .map(|q| Quat {
                            x: q[0],
                            y: q[1],
                            z: q[2],
                            w: q[3],
                        })
                        .collect();
                    if vals.len() != times.len() {
                        return Err("key count mismatch".into());
                    }
                    channels[node].rotation = Some(Track {
                        keys: times
                            .iter()
                            .copied()
                            .zip(vals)
                            .map(|(time, value)| Key { time, value })
                            .collect(),
                        interpolation: interp,
                    });
                }
                ReadOutputs::MorphTargetWeights(_) => {
                    return Err("morph animations unsupported".into())
                }
            }
        }
        clips.push(Clip {
            name: anim.name().unwrap_or("").to_owned(),
            duration,
            channels,
        });
    }
    let a = Asset {
        nodes: out_nodes,
        skins,
        primitives,
        clips,
    };
    // Validate base and all key values as well as times before accepting the asset.
    for node in &a.nodes {
        NodeChannels::default()
            .sample(node.local, 0.)
            .map_err(str::to_owned)?;
    }
    for clip in &a.clips {
        for (i, ch) in clip.channels.iter().enumerate() {
            ch.sample(a.nodes[i].local, 0.).map_err(str::to_owned)?;
        }
    }
    Ok(a)
}
impl Asset {
    pub fn sample_worlds(&self, clip: usize, time: f32) -> Result<Vec<Mat4>, String> {
        let clip = self.clips.get(clip).ok_or("clip index out of range")?;
        if !time.is_finite() {
            return Err("nonfinite time".into());
        }
        let locals: Vec<_> = self
            .nodes
            .iter()
            .zip(&clip.channels)
            .map(|(n, c)| c.sample(n.local, time).map_err(str::to_owned))
            .collect::<Result<_, _>>()?;
        animation_pose::world_matrices(
            &self.nodes.iter().map(|n| n.parent).collect::<Vec<_>>(),
            &locals,
        )
        .map_err(str::to_owned)
    }
    /// Crossfade local poses from two clips; times are supplied by the caller.
    /// This is an experimental full-body blend, with no masks or root-motion handling.
    pub fn blended_worlds(
        &self,
        first: usize,
        first_time: f32,
        second: usize,
        second_time: f32,
        weight: f32,
    ) -> Result<Vec<Mat4>, String> {
        let a = self
            .clips
            .get(first)
            .ok_or("first clip index out of range")?;
        let b = self
            .clips
            .get(second)
            .ok_or("second clip index out of range")?;
        if !first_time.is_finite()
            || !second_time.is_finite()
            || !weight.is_finite()
            || !(0.0..=1.0).contains(&weight)
        {
            return Err("invalid blend time or weight".into());
        }
        let mut locals = Vec::with_capacity(self.nodes.len());
        for ((node, ca), cb) in self.nodes.iter().zip(&a.channels).zip(&b.channels) {
            let pa = ca.sample(node.local, first_time).map_err(str::to_owned)?;
            let pb = cb.sample(node.local, second_time).map_err(str::to_owned)?;
            locals.push(animation_pose::blend_local(pa, pb, weight).map_err(str::to_owned)?);
        }
        animation_pose::world_matrices(
            &self.nodes.iter().map(|n| n.parent).collect::<Vec<_>>(),
            &locals,
        )
        .map_err(str::to_owned)
    }
    /// Build a mesh with positions and normals deformed on the CPU. The caller
    /// must apply `worlds[primitive.node]` when rendering. This is shared input
    /// for either renderer, not GPU skinning, and materials are not imported.
    pub fn mesh(
        &self,
        primitive: usize,
        worlds: &[Mat4],
    ) -> Result<nova3d_core::mesh::Mesh, String> {
        use nova3d_core::mesh::{Mesh, Vertex};
        use nova3d_math::Vec2;
        let p = self
            .primitives
            .get(primitive)
            .ok_or("primitive index out of range")?;
        if worlds.len() != self.nodes.len() {
            return Err("world matrix count mismatch".into());
        }
        let palette = if let Some(s) = p.skin {
            let skin = &self.skins[s];
            Some(
                animation_pose::skin_palette(
                    worlds,
                    worlds[p.node],
                    &skin.joints,
                    &skin.inverse_bind,
                )
                .map_err(str::to_owned)?,
            )
        } else {
            None
        };
        let normal_palette = if let Some(matrices) = &palette {
            let mut result = Vec::with_capacity(matrices.len());
            for m in matrices {
                result.push(m.invert().ok_or("singular skin normal matrix")?.transpose());
            }
            Some(result)
        } else {
            None
        };
        let mut vertices = Vec::with_capacity(p.positions.len());
        for i in 0..p.positions.len() {
            let mut position = p.positions[i];
            let mut normal = p.normals[i];
            if let (Some(mats), Some(nmats)) = (&palette, &normal_palette) {
                let w = &p.influences[i];
                position = animation_pose::skin_position(position, w.joints, w.weights, mats)
                    .map_err(str::to_owned)?;
                let sum: f32 = w.weights.iter().sum();
                let mut n = Vec3::ZERO;
                for (&j, &weight) in w.joints.iter().zip(&w.weights) {
                    if weight > 0. {
                        n += nmats[j].transform_dir(normal) * (weight / sum);
                    }
                }
                if !valid_vec(n) || n.length_sq() <= 1e-20 {
                    return Err("invalid deformed normal".into());
                }
                normal = n.normalize();
            }
            vertices.push(Vertex::new(
                position,
                normal,
                Vec2::new(p.uvs[i][0], p.uvs[i][1]),
            ));
        }
        Ok(Mesh::new(vertices, p.indices.clone()))
    }
    /// Returns mesh-local deformed positions. Rigid attachments use the node world transform separately.
    pub fn positions(&self, primitive: usize, worlds: &[Mat4]) -> Result<Vec<Vec3>, String> {
        let p = self
            .primitives
            .get(primitive)
            .ok_or("primitive index out of range")?;
        if worlds.len() != self.nodes.len() {
            return Err("world matrix count mismatch".into());
        }
        let Some(s) = p.skin else {
            return Ok(p.positions.clone());
        };
        let skin = &self.skins[s];
        let palette =
            animation_pose::skin_palette(worlds, worlds[p.node], &skin.joints, &skin.inverse_bind)
                .map_err(str::to_owned)?;
        p.positions
            .iter()
            .zip(&p.influences)
            .map(|(&pos, w)| {
                animation_pose::skin_position(pos, w.joints, w.weights, &palette)
                    .map_err(str::to_owned)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const FIXTURE: &[u8] = include_bytes!("../tests/fixtures/animacion-sintetica.glb");
    fn near(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-5, "{a} != {b}");
    }
    #[test]
    fn hierarchy_animation_skin_and_rigid_attachment() {
        let a = parse_glb(FIXTURE).unwrap();
        assert_eq!(a.nodes.len(), 4);
        assert_eq!(a.primitives.len(), 2);
        assert_eq!(a.clips.len(), 1);
        for (i, n) in a.nodes.iter().enumerate() {
            assert!(n.parent.is_none_or(|p| p < i));
        }
        let world = a.sample_worlds(0, 0.5).unwrap();
        let p = a.primitives.iter().position(|p| p.skin.is_some()).unwrap();
        let v = a.positions(p, &world).unwrap();
        let mesh = a.mesh(p, &world).unwrap();
        near(mesh.vertices[0].position.x, 0.5);
        near(mesh.vertices[0].normal.z, 1.0);
        near(v[0].x, 0.5);
        near(v[1].x, 1.5);
        let rigid = a.nodes.iter().position(|n| n.name == "rigid").unwrap();
        let pos = world[rigid].transform_point(Vec3::ZERO);
        near(pos.x, 2.5);
        near(pos.z, 1.);
        assert!(a.sample_worlds(1, 0.).is_err());
        assert!(a.sample_worlds(0, f32::NAN).is_err());
        assert!(a.positions(p, &world[..1]).is_err());
    }
    #[test]
    fn step_interpolation_and_singular_normals() {
        let mut asset = parse_glb(FIXTURE).unwrap();
        let joint = asset.nodes.iter().position(|n| n.name == "joint").unwrap();
        asset.clips[0].channels[joint]
            .translation
            .as_mut()
            .unwrap()
            .interpolation = Interpolation::Step;
        let world = asset.sample_worlds(0, 0.5).unwrap();
        let skinned = asset
            .primitives
            .iter()
            .position(|p| p.skin.is_some())
            .unwrap();
        near(
            asset.mesh(skinned, &world).unwrap().vertices[0].position.x,
            0.0,
        );
        asset.skins[0].inverse_bind[0] = Mat4::scaling(0.0);
        assert!(asset.mesh(skinned, &world).is_err());
    }
    #[test]
    fn two_clip_crossfade_endpoints_and_midpoint() {
        let mut asset = parse_glb(FIXTURE).unwrap();
        let mut other = asset.clips[0].clone();
        let joint = asset.nodes.iter().position(|n| n.name == "joint").unwrap();
        for k in &mut other.channels[joint].translation.as_mut().unwrap().keys {
            k.value.x += 2.;
        }
        asset.clips.push(other);
        for (weight, x) in [(0., 2.5), (0.5, 3.5), (1., 4.5)] {
            let world = asset.blended_worlds(0, 0.5, 1, 0.5, weight).unwrap();
            near(world[joint].transform_point(Vec3::ZERO).x, x);
        }
        assert!(asset.blended_worlds(0, 0., 1, 0., 1.1).is_err());
        assert!(asset.blended_worlds(0, 0., 7, 0., 0.5).is_err());
    }
    #[test]
    fn malformed_data_is_rejected() {
        assert!(parse_glb(b"not glb").is_err());
        assert!(parse_glb(&FIXTURE[..20]).is_err());
    }
}
