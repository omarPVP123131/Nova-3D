//! Matemática de Nova 3D: vectores, matrices, cuaterniones, duales,
//! curvas, easing y geometría de intersección. Crate hoja sin
//! dependencias internas del motor.

#![deny(unsafe_code)]
pub mod curves;
pub mod dual_quat;
pub mod easing;
pub mod geom;
pub mod math;

// Acceso plano a los tipos nucleares: `nova3d_math::Vec3` y
// `nova3d_math::math::Vec3` son ambos válidos.
pub use math::{clamp, degrees, radians, Mat4, Quat, Vec2, Vec3, Vec4, PI};
