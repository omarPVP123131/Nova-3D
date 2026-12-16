//! Pinhole perspective / orthographic camera.

use nova3d_math::{Mat4, Vec3};

#[derive(Clone, Debug)]
pub struct Camera {
    pub position: Vec3,
    pub target: Vec3,
    pub up: Vec3,
    /// Vertical field of view, in radians (perspective only).
    pub fov: f32,
    pub aspect: f32,
    pub near: f32,
    pub far: f32,
    /// When set, uses orthographic projection with (left, right, bottom, top).
    pub ortho: Option<(f32, f32, f32, f32)>,
}

impl Camera {
    pub fn new(position: Vec3, target: Vec3, fov: f32, aspect: f32) -> Self {
        Self {
            position,
            target,
            up: Vec3::UP,
            fov,
            aspect,
            near: 0.1,
            far: 1000.0,
            ortho: None,
        }
    }

    /// Orthographic camera covering [-half_w, half_w] x [-half_h, half_h].
    pub fn orthographic(
        position: Vec3,
        target: Vec3,
        half_w: f32,
        half_h: f32,
        near: f32,
        far: f32,
    ) -> Self {
        Self {
            position,
            target,
            up: Vec3::UP,
            fov: 0.0,
            aspect: half_w / half_h,
            near,
            far,
            ortho: Some((-half_w, half_w, -half_h, half_h)),
        }
    }

    /// Camera looking toward the origin from an orbit (`azimuth`, `elevation`)
    /// in radians at `distance`.
    pub fn orbital(
        target: Vec3,
        distance: f32,
        azimuth: f32,
        elevation: f32,
        fov: f32,
        aspect: f32,
    ) -> Self {
        let ce = elevation.cos();
        let position = target
            + Vec3::new(
                distance * azimuth.sin() * ce,
                distance * elevation.sin(),
                distance * azimuth.cos() * ce,
            );
        Self::new(position, target, fov, aspect)
    }

    pub fn look_at(&mut self, target: Vec3) {
        self.target = target;
    }

    pub fn view(&self) -> Mat4 {
        Mat4::look_at(self.position, self.target, self.up)
    }

    pub fn projection(&self) -> Mat4 {
        match self.ortho {
            Some((l, r, b, t)) => Mat4::orthographic(l, r, b, t, self.near, self.far),
            None => Mat4::perspective(self.fov, self.aspect, self.near, self.far),
        }
    }

    pub fn view_projection(&self) -> Mat4 {
        self.projection().mul_mat(&self.view())
    }

    pub fn forward(&self) -> Vec3 {
        (self.target - self.position).normalize()
    }
}
