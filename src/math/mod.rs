//! Self-contained 3D math library: 2/3/4-vectors, 4×4 matrices and quaternions.

pub mod mat4;
pub mod quat;
pub mod vec;

pub use mat4::Mat4;
pub use quat::Quat;
pub use vec::{Vec2, Vec3, Vec4};

/// π as a single-precision float.
pub const PI: f32 = std::f32::consts::PI;

/// Convert degrees to radians.
pub fn radians(deg: f32) -> f32 {
    deg * 0.017_453_292
}

/// Convert radians to degrees.
pub fn degrees(rad: f32) -> f32 {
    rad * 57.295_776
}

/// Linear clamp into `[lo, hi]`.
pub fn clamp(v: f32, lo: f32, hi: f32) -> f32 {
    v.max(lo).min(hi)
}
