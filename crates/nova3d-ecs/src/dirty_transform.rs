//! Dirty-flag transforms (roadmap M1-16): cache the world matrix and only
//! recompute when position/rotation/scale change.

use nova3d_math::{Mat4, Quat, Vec3};

#[derive(Clone, Debug)]
pub struct DirtyTransform {
    pub position: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
    cached: Option<Mat4>,
}

impl Default for DirtyTransform {
    fn default() -> Self {
        Self {
            position: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
            cached: None,
        }
    }
}

impl DirtyTransform {
    pub fn new(position: Vec3) -> Self {
        Self {
            position,
            ..Default::default()
        }
    }

    pub fn set_position(&mut self, pos: Vec3) {
        self.position = pos;
        self.cached = None;
    }

    pub fn set_rotation(&mut self, rot: Quat) {
        self.rotation = rot;
        self.cached = None;
    }

    pub fn set_scale(&mut self, scale: Vec3) {
        self.scale = scale;
        self.cached = None;
    }

    /// Returns the world matrix, recomputing only if dirty.
    pub fn world_matrix(&mut self) -> Mat4 {
        if self.cached.is_none() {
            let m = Mat4::translation(self.position)
                .mul_mat(&self.rotation.to_mat4())
                .mul_mat(&Mat4::scaling_vec(self.scale));
            self.cached = Some(m);
        }
        self.cached.unwrap()
    }

    /// Force a recompute on next `world_matrix` call.
    pub fn invalidate(&mut self) {
        self.cached = None;
    }

    pub fn is_dirty(&self) -> bool {
        self.cached.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caches_until_invalidated() {
        let mut t = DirtyTransform::new(Vec3::new(1.0, 2.0, 3.0));
        assert!(t.is_dirty());
        let m1 = t.world_matrix();
        assert!(!t.is_dirty());
        let m2 = t.world_matrix(); // cached
        assert_eq!(m1.m, m2.m);

        t.set_position(Vec3::new(9.0, 0.0, 0.0));
        assert!(t.is_dirty());
        let m3 = t.world_matrix();
        assert_ne!(m1.m, m3.m);
    }
}
