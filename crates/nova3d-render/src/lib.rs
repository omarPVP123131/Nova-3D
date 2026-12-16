//! Pipeline de render de Nova 3D: rasca por CPU (rasterizador),
//! framebuffer, recorte, sombras, postproceso y el backend software
//! que implementa el trait `Backend`.

pub mod anisotropic;
pub mod backend;
pub mod budget;
pub mod clip;
pub mod color_space;
pub mod culling;
pub mod debug_lines;
pub mod fog;
pub mod framebuffer;
pub mod hdr;
pub mod instancing;
pub mod light_shadows;
pub mod lod;
pub mod picking;
pub mod pipeline_extras;
pub mod pool;
pub mod postprocess;
pub mod quality;
pub mod r2t;
pub mod rasterizer;
pub mod render_extras;
pub mod renderer;
pub mod retro_style;
pub mod shader;
pub mod shadow;
pub mod sorting;

// Superficie plana equivalente a la histórica del crate raíz.
pub use backend::{Backend, RenderMode};
pub use framebuffer::{Framebuffer, Pixel};
pub use nova3d_core::{
    color::Color,
    material::{Material, ShadeMode},
    mesh::{Mesh, Vertex},
    texture::{FilterMode, Texture},
};
pub use nova3d_math as math;
pub use nova3d_math::{Mat4, Quat, Vec2, Vec3, Vec4};
pub use nova3d_scene as scene;
pub use nova3d_scene as camera;
pub use nova3d_scene as light;
pub use nova3d_scene::camera::Camera;
pub use nova3d_scene::light::Light;
pub use nova3d_scene::scene::{Object, Scene, Transform};
pub use renderer::{Renderer, SoftwareBackend};
pub mod arena;
pub mod framegraph;
pub mod skeletal;
pub mod static_batching;
