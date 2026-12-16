//! Modelo de datos de escena de Nova 3D: escena, objetos,
//! transformaciones, cámara y luces.

pub mod camera;
pub mod light;
pub mod scene;

// Superficie plana equivalente a la histórica del crate raíz.
pub use camera::Camera;
pub use light::Light;
pub use scene::{Object, Scene, Transform};
pub mod scene_extras;
pub mod subscene;
