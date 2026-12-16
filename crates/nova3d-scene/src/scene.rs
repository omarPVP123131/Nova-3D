//! Scene graph: objects (mesh + material + transform), lights and background.

use nova3d_core::color::Color;
use crate::light::Light;
use nova3d_core::material::Material;
use nova3d_math::{Mat4, Quat, Vec3};
use nova3d_core::mesh::Mesh;

/// Translation + rotation (quaternion) + scale, decomposed for easy editing.
#[derive(Clone, Debug)]
pub struct Transform {
    pub position: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            position: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        }
    }
}

impl Transform {
    pub fn at(position: Vec3) -> Self {
        Self {
            position,
            ..Default::default()
        }
    }

    pub fn with_rotation(mut self, rotation: Quat) -> Self {
        self.rotation = rotation;
        self
    }

    pub fn with_scale(mut self, scale: Vec3) -> Self {
        self.scale = scale;
        self
    }

    /// Compose into a single model matrix (translation * rotation * scale).
    pub fn to_matrix(&self) -> Mat4 {
        Mat4::translation(self.position)
            .mul_mat(&self.rotation.to_mat4())
            .mul_mat(&Mat4::scaling_vec(self.scale))
    }
}

/// A renderable object in the scene.
#[derive(Clone, Debug)]
pub struct Object {
    pub mesh: Mesh,
    pub material: Material,
    pub transform: Mat4,
}

impl Object {
    pub fn new(mesh: Mesh, material: Material) -> Self {
        Self {
            mesh,
            material,
            transform: Mat4::identity(),
        }
    }

    /// Place the object using a decomposed [`Transform`].
    pub fn with_transform(mut self, transform: &Transform) -> Self {
        self.transform = transform.to_matrix();
        self
    }

    /// Place the object using a raw model matrix.
    pub fn with_matrix(mut self, matrix: Mat4) -> Self {
        self.transform = matrix;
        self
    }
}

pub struct Scene {
    pub objects: Vec<Object>,
    pub lights: Vec<Light>,
    pub background: Color,
}

impl Default for Scene {
    fn default() -> Self {
        Self::new()
    }
}

impl Scene {
    pub fn new() -> Self {
        Self {
            objects: Vec::new(),
            lights: Vec::new(),
            background: Color::BLACK,
        }
    }

    pub fn add_object(&mut self, object: Object) -> &mut Object {
        self.objects.push(object);
        self.objects.last_mut().unwrap()
    }

    pub fn add_light(&mut self, light: Light) {
        self.lights.push(light);
    }

    pub fn triangle_count(&self) -> usize {
        self.objects.iter().map(|o| o.mesh.triangle_count()).sum()
    }
}
