//! Experimental animation pose sampling and skin palette construction.
//!
//! This does not load glTF, retarget rigs, skin normals or integrate a renderer.
//! Nodes must be parent-before-child and include intermediary non-joint nodes.
use nova3d_math::{Mat4, Quat, Vec3};

#[derive(Clone, Copy, Debug)]
pub struct LocalPose {
    pub translation: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
}
impl Default for LocalPose {
    fn default() -> Self {
        Self {
            translation: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            scale: Vec3::new(1., 1., 1.),
        }
    }
}
impl LocalPose {
    pub fn matrix(self) -> Mat4 {
        Mat4::translation(self.translation)
            .mul_mat(&self.rotation.to_mat4())
            .mul_mat(&Mat4::scaling_vec(self.scale))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interpolation {
    Step,
    Linear,
}
#[derive(Clone, Copy, Debug)]
pub struct Key<T> {
    pub time: f32,
    pub value: T,
}
#[derive(Clone, Debug)]
pub struct Track<T> {
    pub keys: Vec<Key<T>>,
    pub interpolation: Interpolation,
}
impl<T: Copy> Track<T> {
    /// Returns a segment with a clamped interpolation fraction. Empty, unordered,
    /// repeated or non-finite times are rejected instead of silently guessing.
    fn segment(&self, time: f32) -> Result<(T, T, f32), &'static str> {
        if !time.is_finite() || self.keys.is_empty() {
            return Err("invalid time or empty track");
        }
        if self.keys.iter().any(|k| !k.time.is_finite())
            || self
                .keys
                .windows(2)
                .any(|pair| pair[0].time >= pair[1].time)
        {
            return Err("key times must be finite and strictly increasing");
        }
        let first = &self.keys[0];
        if time <= first.time {
            return Ok((first.value, first.value, 0.));
        }
        let last = &self.keys[self.keys.len() - 1];
        if time >= last.time {
            return Ok((last.value, last.value, 0.));
        }
        let end = self.keys.partition_point(|k| k.time <= time);
        let (a, b) = (&self.keys[end - 1], &self.keys[end]);
        let t = if self.interpolation == Interpolation::Step {
            0.
        } else {
            (time - a.time) / (b.time - a.time)
        };
        Ok((a.value, b.value, t))
    }
}
fn finite_vec(v: Vec3) -> bool {
    v.x.is_finite() && v.y.is_finite() && v.z.is_finite()
}
fn finite_quat(q: Quat) -> bool {
    q.x.is_finite()
        && q.y.is_finite()
        && q.z.is_finite()
        && q.w.is_finite()
        && q.length_sq().is_finite()
        && q.length_sq() > 1e-12
}
impl Track<Vec3> {
    pub fn sample(&self, time: f32) -> Result<Vec3, &'static str> {
        if self.keys.iter().any(|k| !finite_vec(k.value)) {
            return Err("invalid vector");
        }
        let (a, b, t) = self.segment(time)?;
        Ok(a * (1. - t) + b * t)
    }
}
impl Track<Quat> {
    /// Unit quaternion SLERP, taking the shortest path; q and -q encode the same rotation.
    pub fn sample(&self, time: f32) -> Result<Quat, &'static str> {
        if self.keys.iter().any(|k| !finite_quat(k.value)) {
            return Err("invalid rotation");
        }
        let (a, b, t) = self.segment(time)?;
        let a = a.normalize();
        let mut b = b.normalize();
        let mut dot = a.x * b.x + a.y * b.y + a.z * b.z + a.w * b.w;
        if dot < 0. {
            b = b * -1.;
            dot = -dot;
        }
        let dot = dot.clamp(-1., 1.);
        let (wa, wb) = if dot > 0.9995 {
            (1. - t, t)
        } else {
            let angle = dot.acos();
            let s = angle.sin();
            (((1. - t) * angle).sin() / s, (t * angle).sin() / s)
        };
        Ok(Quat {
            x: a.x * wa + b.x * wb,
            y: a.y * wa + b.y * wb,
            z: a.z * wa + b.z * wb,
            w: a.w * wa + b.w * wb,
        }
        .normalize())
    }
}

#[derive(Clone, Debug, Default)]
pub struct NodeChannels {
    pub translation: Option<Track<Vec3>>,
    pub rotation: Option<Track<Quat>>,
    pub scale: Option<Track<Vec3>>,
}
impl NodeChannels {
    /// Absent channels preserve the node's default pose, not identity.
    pub fn sample(&self, base: LocalPose, time: f32) -> Result<LocalPose, &'static str> {
        if !time.is_finite()
            || !finite_vec(base.translation)
            || !finite_vec(base.scale)
            || !finite_quat(base.rotation)
        {
            return Err("invalid base pose or time");
        }
        Ok(LocalPose {
            translation: match &self.translation {
                Some(t) => t.sample(time)?,
                None => base.translation,
            },
            rotation: match &self.rotation {
                Some(t) => t.sample(time)?,
                None => base.rotation,
            },
            scale: match &self.scale {
                Some(t) => t.sample(time)?,
                None => base.scale,
            },
        })
    }
}
/// Blend two local TRS poses. Weight must be finite and inside [0, 1].
/// This does not decide animation state, loop timing or root motion.
pub fn blend_local(a: LocalPose, b: LocalPose, weight: f32) -> Result<LocalPose, &'static str> {
    if !weight.is_finite()
        || !(0.0..=1.0).contains(&weight)
        || !finite_vec(a.translation)
        || !finite_vec(b.translation)
        || !finite_vec(a.scale)
        || !finite_vec(b.scale)
        || !finite_quat(a.rotation)
        || !finite_quat(b.rotation)
    {
        return Err("invalid blend poses or weight");
    }
    let rotation = Track {
        keys: vec![
            Key {
                time: 0.,
                value: a.rotation,
            },
            Key {
                time: 1.,
                value: b.rotation,
            },
        ],
        interpolation: Interpolation::Linear,
    }
    .sample(weight)?;
    Ok(LocalPose {
        translation: a.translation * (1. - weight) + b.translation * weight,
        rotation,
        scale: a.scale * (1. - weight) + b.scale * weight,
    })
}
/// Compute global node matrices. Parent indices must precede children.
pub fn world_matrices(
    parents: &[Option<usize>],
    locals: &[LocalPose],
) -> Result<Vec<Mat4>, &'static str> {
    if parents.len() != locals.len() {
        return Err("parent/pose count mismatch");
    }
    let mut result: Vec<Mat4> = Vec::with_capacity(locals.len());
    for (i, (parent, local)) in parents.iter().zip(locals).enumerate() {
        if !finite_vec(local.translation)
            || !finite_vec(local.scale)
            || !finite_quat(local.rotation)
        {
            return Err("invalid local pose");
        }
        let m = local.matrix();
        result.push(match *parent {
            Some(p) if p < i => result[p].mul_mat(&m),
            Some(_) => return Err("invalid hierarchy order"),
            None => m,
        });
    }
    Ok(result)
}
/// Skin palette in mesh-local coordinates: inverse(mesh_world) * joint_world * inverse_bind.
/// The supplied inverse bind matrices are authoritative; a current T pose is not necessarily bind pose.
pub fn skin_palette(
    worlds: &[Mat4],
    mesh_world: Mat4,
    joints: &[usize],
    inverse_bind: &[Mat4],
) -> Result<Vec<Mat4>, &'static str> {
    if joints.len() != inverse_bind.len() {
        return Err("joint/inverse bind count mismatch");
    }
    if mesh_world.m.iter().any(|v| !v.is_finite())
        || inverse_bind
            .iter()
            .any(|m| m.m.iter().any(|v| !v.is_finite()))
        || worlds.iter().any(|m| m.m.iter().any(|v| !v.is_finite()))
    {
        return Err("nonfinite matrix");
    }
    let inv_mesh = mesh_world.invert().ok_or("singular mesh transform")?;
    joints
        .iter()
        .zip(inverse_bind)
        .map(|(&j, bind)| {
            worlds
                .get(j)
                .map(|w| inv_mesh.mul_mat(w).mul_mat(bind))
                .ok_or("joint out of range")
        })
        .collect()
}
/// Skin one position, normalizing nonnegative weights. Reject malformed influences.
pub fn skin_position(
    position: Vec3,
    joints: [usize; 4],
    weights: [f32; 4],
    palette: &[Mat4],
) -> Result<Vec3, &'static str> {
    if !finite_vec(position) || weights.iter().any(|w| !w.is_finite() || *w < 0.) {
        return Err("invalid vertex or weights");
    }
    let sum: f32 = weights.iter().sum();
    if !sum.is_finite() || sum <= 1e-8 {
        return Err("vertex has no valid weight");
    }
    let mut result = Vec3::ZERO;
    for (j, w) in joints.into_iter().zip(weights) {
        if w > 0. {
            let m = palette.get(j).ok_or("vertex joint out of range")?;
            if m.m.iter().any(|v| !v.is_finite()) {
                return Err("nonfinite palette");
            }
            result += m.transform_point(position) * (w / sum);
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn close(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-4, "{a} != {b}");
    }
    #[test]
    fn lerp_step_clamp_and_invalid() {
        let mut t = Track {
            keys: vec![
                Key {
                    time: 1.,
                    value: Vec3::ZERO,
                },
                Key {
                    time: 3.,
                    value: Vec3::new(4., 0., 0.),
                },
            ],
            interpolation: Interpolation::Linear,
        };
        close(t.sample(2.).unwrap().x, 2.);
        close(t.sample(0.).unwrap().x, 0.);
        close(t.sample(5.).unwrap().x, 4.);
        t.interpolation = Interpolation::Step;
        close(t.sample(2.).unwrap().x, 0.);
        close(t.sample(3.).unwrap().x, 4.);
        t.keys[1].time = 1.;
        assert!(t.sample(1.).is_err());
        assert!(t.sample(f32::NAN).is_err());
    }
    #[test]
    fn quaternion_shortest_path_and_rotation() {
        let q = Quat::from_axis_angle(Vec3::new(0., 0., 1.), std::f32::consts::FRAC_PI_2);
        let track = Track {
            keys: vec![
                Key {
                    time: 0.,
                    value: Quat::IDENTITY,
                },
                Key {
                    time: 1.,
                    value: q * -1.,
                },
            ],
            interpolation: Interpolation::Linear,
        };
        let p = track
            .sample(0.5)
            .unwrap()
            .to_mat4()
            .transform_point(Vec3::new(1., 0., 0.));
        close(p.x, std::f32::consts::FRAC_1_SQRT_2);
        close(p.y, std::f32::consts::FRAC_1_SQRT_2);
    }
    #[test]
    fn default_channels_and_parent_hierarchy() {
        let base = LocalPose {
            translation: Vec3::new(2., 0., 0.),
            ..Default::default()
        };
        let ch = NodeChannels::default();
        let pose = ch.sample(base, 0.).unwrap();
        close(pose.translation.x, 2.);
        let worlds = world_matrices(&[None, Some(0)], &[base, base]).unwrap();
        close(worlds[1].transform_point(Vec3::ZERO).x, 4.);
        assert!(world_matrices(&[Some(1), None], &[base, base]).is_err());
        assert!(world_matrices(&[None], &[]).is_err());
    }
    #[test]
    fn bind_mesh_space_and_deformation() {
        let j = Mat4::translation(Vec3::new(3., 0., 0.));
        let mesh = Mat4::translation(Vec3::new(1., 0., 0.));
        // inverse bind encodes the bind relation, not simply inverse current joint.
        let inv_bind = Mat4::translation(Vec3::new(-2., 0., 0.));
        let palette = skin_palette(&[j], mesh, &[0], &[inv_bind]).unwrap();
        close(
            skin_position(Vec3::new(5., 0., 0.), [0; 4], [1., 0., 0., 0.], &palette)
                .unwrap()
                .x,
            5.,
        );
        let moved = skin_palette(
            &[Mat4::translation(Vec3::new(5., 0., 0.))],
            mesh,
            &[0],
            &[inv_bind],
        )
        .unwrap();
        close(
            skin_position(Vec3::new(5., 0., 0.), [0; 4], [0.4, 0., 0., 0.], &moved)
                .unwrap()
                .x,
            7.,
        );
        assert!(skin_position(Vec3::ZERO, [1, 0, 0, 0], [1., 0., 0., 0.], &moved).is_err());
        assert!(skin_position(Vec3::ZERO, [0; 4], [0.; 4], &moved).is_err());
        assert!(skin_palette(&[j], Mat4::scaling(0.), &[0], &[inv_bind]).is_err());
    }
    #[test]
    fn quaternius_walk_rotation_sample() {
        // UAL1 Standard, Walk_Loop, upperarm_l, first two keys; CC0.
        let t = Track {
            keys: vec![
                Key {
                    time: 0.0,
                    value: Quat {
                        x: -0.29736099,
                        y: 0.65644693,
                        z: -0.53897762,
                        w: 0.43606997,
                    },
                },
                Key {
                    time: 0.033333335,
                    value: Quat {
                        x: -0.29850027,
                        y: 0.65665698,
                        z: -0.53794271,
                        w: 0.43625316,
                    },
                },
            ],
            interpolation: Interpolation::Linear,
        };
        let q = t.sample(0.0166666675).unwrap();
        close(q.x, -0.2979306);
        close(q.y, 0.6565520);
        close(q.z, -0.5384602);
        close(q.w, 0.4361616);
        close(q.length_sq(), 1.0);
        let invalid = Track {
            keys: vec![Key {
                time: 0.,
                value: Quat {
                    x: f32::MAX,
                    y: 0.,
                    z: 0.,
                    w: 1.,
                },
            }],
            interpolation: Interpolation::Linear,
        };
        assert!(invalid.sample(0.).is_err());
    }
    #[test]
    fn blend_local_interpolates_and_rejects_invalid_weights() {
        let a = LocalPose::default();
        let b = LocalPose {
            translation: Vec3::new(2., 0., 0.),
            rotation: Quat::from_axis_angle(Vec3::new(0., 0., 1.), std::f32::consts::FRAC_PI_2),
            scale: Vec3::new(3., 1., 1.),
        };
        let mid = blend_local(a, b, 0.5).unwrap();
        close(mid.translation.x, 1.);
        close(mid.scale.x, 2.);
        let p = mid
            .rotation
            .to_mat4()
            .transform_point(Vec3::new(1., 0., 0.));
        close(p.x, std::f32::consts::FRAC_1_SQRT_2);
        close(p.y, std::f32::consts::FRAC_1_SQRT_2);
        assert!(blend_local(a, b, -0.01).is_err());
        assert!(blend_local(a, b, f32::NAN).is_err());
        close(blend_local(a, b, 0.).unwrap().translation.x, 0.);
        close(blend_local(a, b, 1.).unwrap().translation.x, 2.);
    }
}

/// Apply positional two-bone IK directly to a sampled world-pose hierarchy.
/// The three indices must form a direct root -> middle -> end chain. A rigid
/// rotation is applied to every descendant, preserving the existing finger pose.
/// The caller owns the space of `target` and `pole`; both must use the same
/// world space as `worlds`. No wrist orientation, limits or collisions are solved.
/// On error `worlds` remains unchanged.
pub fn apply_two_bone_ik(
    parents: &[Option<usize>],
    worlds: &mut [Mat4],
    root: usize,
    middle: usize,
    end: usize,
    target: Vec3,
    pole: Vec3,
) -> Result<crate::ik::PoleSolution, &'static str> {
    if parents.len() != worlds.len()
        || root >= worlds.len()
        || middle >= worlds.len()
        || end >= worlds.len()
        || parents[middle] != Some(root)
        || parents[end] != Some(middle)
    {
        return Err("invalid IK hierarchy or chain");
    }
    for (i, p) in parents.iter().enumerate() {
        if p.is_some_and(|j| j >= i) || worlds[i].m.iter().any(|v| !v.is_finite()) {
            return Err("invalid hierarchy or world matrix");
        }
    }
    let point = |m: &Mat4| m.transform_point(Vec3::ZERO);
    let (r, m, e) = (
        point(&worlds[root]),
        point(&worlds[middle]),
        point(&worlds[end]),
    );
    let solution = crate::ik::solve_two_bone_pole(r, m, e, target, pole)?;
    fn align(a: Vec3, b: Vec3) -> Result<Mat4, &'static str> {
        let al = a.length();
        let bl = b.length();
        if !al.is_finite() || !bl.is_finite() || al < 1e-6 || bl < 1e-6 {
            return Err("invalid rotation direction");
        }
        let a = a * (1. / al);
        let b = b * (1. / bl);
        let dot = a.dot(b).clamp(-1., 1.);
        let cross = a.cross(b);
        let sin = cross.length();
        if sin < 1e-7 && dot > 0. {
            return Ok(Mat4::identity());
        }
        let axis = if sin < 1e-7 {
            let basis = if a.x.abs() < 0.8 {
                Vec3::RIGHT
            } else {
                Vec3::UP
            };
            a.cross(basis).normalize()
        } else {
            cross * (1. / sin)
        };
        Ok(Quat::from_axis_angle(axis, sin.atan2(dot)).to_mat4())
    }
    fn pivot(p: Vec3, r: Mat4) -> Mat4 {
        Mat4::translation(p)
            .mul_mat(&r)
            .mul_mat(&Mat4::translation(-p))
    }
    fn descendants(parents: &[Option<usize>], root: usize) -> Vec<bool> {
        let mut affected = vec![false; parents.len()];
        affected[root] = true;
        for i in root + 1..parents.len() {
            affected[i] = parents[i].is_some_and(|p| affected[p]);
        }
        affected
    }
    let mut result = worlds.to_vec();
    let a = pivot(r, align(m - r, solution.middle - r)?);
    for (i, yes) in descendants(parents, root).iter().enumerate() {
        if *yes {
            result[i] = a.mul_mat(&result[i]);
        }
    }
    let m2 = point(&result[middle]);
    let e2 = point(&result[end]);
    let b = pivot(m2, align(e2 - m2, solution.end - solution.middle)?);
    for (i, yes) in descendants(parents, middle).iter().enumerate() {
        if *yes {
            result[i] = b.mul_mat(&result[i]);
        }
    }
    if result.iter().any(|m| m.m.iter().any(|v| !v.is_finite())) {
        return Err("nonfinite IK result");
    }
    worlds.copy_from_slice(&result);
    Ok(solution)
}

#[cfg(test)]
mod world_ik_tests {
    use super::*;
    #[test]
    fn reaches_target_and_moves_only_chain_descendants() {
        let parents = [None, Some(0), Some(1), Some(2), None];
        let mut worlds = [
            Mat4::translation(Vec3::ZERO),
            Mat4::translation(Vec3::RIGHT),
            Mat4::translation(Vec3::RIGHT * 2.),
            Mat4::translation(Vec3::new(2.5, 0., 0.)),
            Mat4::translation(Vec3::UP * 4.),
        ];
        let old = worlds[4];
        let target = Vec3::new(1., 1., 0.);
        let s = apply_two_bone_ik(
            &parents,
            &mut worlds,
            0,
            1,
            2,
            target,
            Vec3::new(0., 0., 1.),
        )
        .unwrap();
        assert!(!s.clamped);
        assert!((worlds[2].transform_point(Vec3::ZERO) - target).length() < 1e-5);
        assert!((worlds[1].transform_point(Vec3::ZERO) - s.middle).length() < 1e-5);
        assert_eq!(worlds[4], old);
        assert!(((worlds[3].transform_point(Vec3::ZERO) - target).length() - 0.5).abs() < 1e-5);
    }
    #[test]
    fn current_target_and_elbow_leave_pose_unchanged() {
        let p = [None, Some(0), Some(1)];
        let mut w = [
            Mat4::identity(),
            Mat4::translation(Vec3::new(0.8, 0.6, 0.)),
            Mat4::translation(Vec3::new(1.8, 0.6, 0.)),
        ];
        let before = w;
        let end = w[2].transform_point(Vec3::ZERO);
        let elbow = w[1].transform_point(Vec3::ZERO);
        apply_two_bone_ik(&p, &mut w, 0, 1, 2, end, elbow).unwrap();
        for (a, b) in w.iter().zip(before.iter()) {
            assert!(a.m.iter().zip(b.m).all(|(x, y)| (x - y).abs() < 1e-5));
        }
    }
    #[test]
    fn invalid_input_does_not_mutate() {
        let p = [None, Some(0), Some(1)];
        let mut w = [
            Mat4::identity(),
            Mat4::translation(Vec3::RIGHT),
            Mat4::translation(Vec3::RIGHT * 2.),
        ];
        let before = w;
        assert!(apply_two_bone_ik(&p, &mut w, 0, 1, 2, Vec3::RIGHT, Vec3::RIGHT).is_err());
        assert_eq!(w, before);
        assert!(apply_two_bone_ik(&p, &mut w, 0, 2, 1, Vec3::UP, Vec3::RIGHT).is_err());
        assert_eq!(w, before);
    }
    #[test]
    fn antiparallel_and_clamped_target_stay_finite() {
        let p = [None, Some(0), Some(1)];
        let mut w = [
            Mat4::identity(),
            Mat4::translation(Vec3::RIGHT),
            Mat4::translation(Vec3::RIGHT * 2.),
        ];
        let s = apply_two_bone_ik(&p, &mut w, 0, 1, 2, Vec3::new(-10., 0., 0.), Vec3::UP).unwrap();
        assert!(s.clamped);
        assert!((w[2].transform_point(Vec3::ZERO) - Vec3::new(-2., 0., 0.)).length() < 1e-4);
    }
}
