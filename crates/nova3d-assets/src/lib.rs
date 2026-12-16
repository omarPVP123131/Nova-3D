//! Carga de assets de Nova 3D: GLTF/GLB (estático y animado), OBJ,
//! atlas de texturas, sistema de archivos virtual, joints e IK de
//! dos huesos usada por las poses.

pub mod atlas;
pub mod gltf;
pub mod ik;
pub mod joints;
pub mod obj;
pub mod vfs;

/// Muestreo experimental de poses, compartido con el importador
/// opcional de GLB animado.
pub mod animation_pose;

#[cfg(feature = "animated-gltf")]
pub mod animated_gltf;
pub mod asset_extras;
pub mod asset_validation;
pub mod assets;
