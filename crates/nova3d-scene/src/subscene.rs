//! Sub-scenes and additive loading (roadmap M6-86): merge scene fragments into
//! a main scene for streaming / modular level assembly.

use nova3d_core::color::Color;
use crate::light::Light;
use crate::scene::{Object, Scene};

/// A fragment of a scene that can be merged into a main [`Scene`].
#[derive(Clone, Debug, Default)]
pub struct SubScene {
    pub objects: Vec<Object>,
    pub lights: Vec<Light>,
    pub background: Option<Color>,
}

impl SubScene {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_object(&mut self, obj: Object) {
        self.objects.push(obj);
    }

    pub fn add_light(&mut self, light: Light) {
        self.lights.push(light);
    }

    /// Merge this sub-scene into `target`.
    pub fn merge_into(&self, target: &mut Scene) {
        for obj in &self.objects {
            target.add_object(
                Object::new(obj.mesh.clone(), obj.material.clone()).with_matrix(obj.transform),
            );
        }
        for light in &self.lights {
            target.add_light(light.clone());
        }
        if let Some(bg) = self.background {
            target.background = bg;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nova3d_core::primitives;

    #[test]
    fn merge_adds_objects_and_lights() {
        let mut sub = SubScene::new();
        sub.add_object(Object::new(
            primitives::cube(1.0),
            nova3d_core::material::Material::default(),
        ));
        sub.add_light(crate::Light::ambient(Color::WHITE, 0.3));

        let mut scene = Scene::new();
        assert_eq!(scene.objects.len(), 0);
        sub.merge_into(&mut scene);
        assert_eq!(scene.objects.len(), 1);
        assert_eq!(scene.lights.len(), 1);
    }
}
