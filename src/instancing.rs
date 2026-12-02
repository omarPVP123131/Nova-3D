//! Instancing helpers (roadmap M6-84): collect many world transforms that share
//! a mesh, so the renderer can batch them into one draw.

use crate::math::Mat4;

/// A batch of instance transforms for a single shared mesh.
#[derive(Default)]
pub struct InstanceBatch {
    pub transforms: Vec<Mat4>,
}

impl InstanceBatch {
    pub fn new() -> Self {
        Self {
            transforms: Vec::new(),
        }
    }
    pub fn add(&mut self, transform: Mat4) -> &mut Self {
        self.transforms.push(transform);
        self
    }
    pub fn count(&self) -> usize {
        self.transforms.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collects_instances() {
        let mut b = InstanceBatch::new();
        b.add(Mat4::identity()).add(Mat4::identity());
        assert_eq!(b.count(), 2);
    }
}
