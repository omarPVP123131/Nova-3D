//! Tipos nucleares de Nova 3D: color, mallas, texturas y material.
//! Sin dependencias del motor salvo la matemática y el decodificador
//! de imágenes.

pub mod color;
pub mod material;
pub mod primitives;
pub mod mesh;
pub mod texture;
pub mod dedup;
pub mod mesh_binary;
pub mod noise;
pub mod normal_map;
pub mod procedural;
