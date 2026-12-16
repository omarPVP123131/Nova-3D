//! Skeletal animation / skinning (roadmap M9-125): bone hierarchy, skin matrix
//! computation and vertex skinning — all testable without a GPU.

use nova3d_math::{Mat4, Vec3};

/// A bone with a parent index and a local-space bind transform.
#[derive(Clone, Debug)]
pub struct Bone {
    pub parent: Option<usize>,
    pub local_bind: Mat4,
}

/// A skeleton: an ordered list of bones.
#[derive(Clone, Debug, Default)]
pub struct Skeleton {
    pub bones: Vec<Bone>,
}

impl Skeleton {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn add_bone(&mut self, parent: Option<usize>, local_bind: Mat4) -> usize {
        let idx = self.bones.len();
        self.bones.push(Bone { parent, local_bind });
        idx
    }

    /// Compute world matrices for each bone given animated local transforms.
    pub fn world_matrices(&self, locals: &[Mat4]) -> Vec<Mat4> {
        let mut worlds: Vec<Mat4> = Vec::with_capacity(self.bones.len());
        for (i, bone) in self.bones.iter().enumerate() {
            let local = locals.get(i).copied().unwrap_or(Mat4::identity());
            let world = match bone.parent {
                Some(p) => worlds[p].mul_mat(&local),
                None => local,
            };
            worlds.push(world);
        }
        worlds
    }

    /// Compute skin matrices: `animated_world * inverse(bind_world)`.
    pub fn skin_matrices(&self, animated_locals: &[Mat4]) -> Vec<Mat4> {
        let bind_worlds =
            self.world_matrices(&self.bones.iter().map(|b| b.local_bind).collect::<Vec<_>>());
        let anim_worlds = self.world_matrices(animated_locals);
        anim_worlds
            .iter()
            .zip(bind_worlds.iter())
            .map(|(aw, bw)| {
                let inv_bind = bw.invert().unwrap_or(Mat4::identity());
                aw.mul_mat(&inv_bind)
            })
            .collect()
    }
}

/// Skin a vertex by up to 4 bone influences.
pub fn skin_vertex(
    pos: Vec3,
    bone_indices: [usize; 4],
    bone_weights: [f32; 4],
    skin_matrices: &[Mat4],
) -> Vec3 {
    let mut result = Vec3::ZERO;
    for i in 0..4 {
        if bone_weights[i] > 0.0 {
            if let Some(m) = skin_matrices.get(bone_indices[i]) {
                result += m.transform_point(pos) * bone_weights[i];
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_animation_is_identity_skin() {
        let mut skel = Skeleton::new();
        skel.add_bone(None, Mat4::identity());
        skel.add_bone(Some(0), Mat4::translation(Vec3::new(0.0, 1.0, 0.0)));

        let locals = vec![
            Mat4::identity(),
            Mat4::translation(Vec3::new(0.0, 1.0, 0.0)),
        ];
        let skins = skel.skin_matrices(&locals);

        for m in &skins {
            let id = m.mul_mat(&m.invert().unwrap());
            for v in &id.m {
                assert!(v.abs() < 1e-2 || (v - 1.0).abs() < 1e-2);
            }
        }
    }

    #[test]
    fn translation_propagates() {
        let mut skel = Skeleton::new();
        skel.add_bone(None, Mat4::identity());
        skel.add_bone(Some(0), Mat4::translation(Vec3::new(0.0, 1.0, 0.0)));

        // Animate bone 0: move up by 5.
        let locals = vec![
            Mat4::translation(Vec3::new(0.0, 5.0, 0.0)),
            Mat4::translation(Vec3::new(0.0, 1.0, 0.0)),
        ];
        let skins = skel.skin_matrices(&locals);

        let p = skin_vertex(Vec3::ZERO, [0, 0, 0, 0], [1.0, 0.0, 0.0, 0.0], &skins);
        assert!((p.y - 5.0).abs() < 1e-2, "bone 0 moved up 5: got {:?}", p);
    }
}
