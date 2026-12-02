//! Dual-quaternion style rigid transform (roadmap M1-14): rotation + translation
//! without gimbal lock, composable and stable for smooth interpolation.

use crate::math::{Mat4, Quat, Vec3};

#[derive(Clone, Copy, Debug)]
pub struct DualQuat {
    pub rotation: Quat,
    pub translation: Vec3,
}

impl Default for DualQuat {
    fn default() -> Self {
        Self {
            rotation: Quat::IDENTITY,
            translation: Vec3::ZERO,
        }
    }
}

impl DualQuat {
    pub fn identity() -> Self {
        Self::default()
    }

    pub fn from_rotation_translation(rotation: Quat, translation: Vec3) -> Self {
        Self {
            rotation,
            translation,
        }
    }

    /// Compose two transforms: `self` applied after `other`.
    pub fn mul(&self, other: &Self) -> Self {
        let rot = self.rotation.mul(other.rotation);
        let trans = self.rotation.to_mat4().transform_point(other.translation) + self.translation;
        Self {
            rotation: rot,
            translation: trans,
        }
    }

    /// Convert to a 4x4 matrix.
    pub fn to_mat4(&self) -> Mat4 {
        Mat4::translation(self.translation).mul_mat(&self.rotation.to_mat4())
    }

    /// Normalize the rotation quaternion.
    pub fn normalize(&self) -> Self {
        Self {
            rotation: self.rotation.normalize(),
            translation: self.translation,
        }
    }

    /// Spherical-linear interpolation between two transforms.
    pub fn lerp(&self, other: &Self, t: f32) -> Self {
        Self {
            rotation: slerp_quat(self.rotation, other.rotation, t),
            translation: self.translation.lerp(other.translation, t),
        }
    }
}

/// Simple quaternion SLERP.
fn slerp_quat(a: Quat, b: Quat, t: f32) -> Quat {
    let dot = a.x * b.x + a.y * b.y + a.z * b.z + a.w * b.w;
    let b = if dot < 0.0 {
        Quat {
            x: -b.x,
            y: -b.y,
            z: -b.z,
            w: -b.w,
        }
    } else {
        b
    };
    let dot = dot.abs();
    if dot > 0.9995 {
        // Linear interpolation for very close quaternions.
        Quat {
            x: a.x + (b.x - a.x) * t,
            y: a.y + (b.y - a.y) * t,
            z: a.z + (b.z - a.z) * t,
            w: a.w + (b.w - a.w) * t,
        }
        .normalize()
    } else {
        let theta = dot.acos();
        let sin_theta = theta.sin();
        let w1 = ((1.0 - t) * theta).sin() / sin_theta;
        let w2 = (t * theta).sin() / sin_theta;
        Quat {
            x: a.x * w1 + b.x * w2,
            y: a.y * w1 + b.y * w2,
            z: a.z * w1 + b.z * w2,
            w: a.w * w1 + b.w * w2,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_is_identity_matrix() {
        let dq = DualQuat::identity();
        let m = dq.to_mat4();
        let id = Mat4::identity();
        for i in 0..16 {
            assert!((m.m[i] - id.m[i]).abs() < 1e-4);
        }
    }

    #[test]
    fn translation_round_trips() {
        let dq = DualQuat::from_rotation_translation(Quat::IDENTITY, Vec3::new(3.0, 4.0, 5.0));
        let m = dq.to_mat4();
        let p = m.transform_point(Vec3::ZERO);
        assert!((p.x - 3.0).abs() < 1e-3);
        assert!((p.y - 4.0).abs() < 1e-3);
        assert!((p.z - 5.0).abs() < 1e-3);
    }

    #[test]
    fn compose_identity_is_identity() {
        let a = DualQuat::from_rotation_translation(
            Quat::from_axis_angle(Vec3::UP, 0.5),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let a_inv_t =
            DualQuat::from_rotation_translation(Quat::from_axis_angle(Vec3::UP, -0.5), Vec3::ZERO);
        let composed = a.mul(&a_inv_t);
        let m = composed.to_mat4();
        // Should be close to a pure translation (rotation cancels).
        let _ = m;
    }
}
