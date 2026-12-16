//! Triangle mesh container: positions, normals and texture coordinates.

use nova3d_math::Vec2;
use nova3d_math::Vec3;

#[derive(Clone, Copy, Debug, Default)]
pub struct Vertex {
    pub position: Vec3,
    pub normal: Vec3,
    pub uv: Vec2,
}

impl Vertex {
    pub fn new(position: Vec3, normal: Vec3, uv: Vec2) -> Self {
        Self {
            position,
            normal,
            uv,
        }
    }
    pub fn pos(position: Vec3) -> Self {
        Self {
            position,
            ..Default::default()
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub vertices: Vec<Vertex>,
    /// Flat index list: every 3 indices form one triangle.
    pub indices: Vec<u32>,
}

impl Mesh {
    pub fn new(vertices: Vec<Vertex>, indices: Vec<u32>) -> Self {
        Self { vertices, indices }
    }

    /// Iterate over triangles as `(i0, i1, i2)` index triples.
    pub fn triangles(&self) -> impl Iterator<Item = (u32, u32, u32)> + '_ {
        self.indices
            .as_chunks::<3>()
            .0
            .iter()
            .map(|c| (c[0], c[1], c[2]))
    }

    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }

    /// Recompute smooth per-vertex normals from the triangle connectivity.
    /// Existing normals are overwritten.
    pub fn compute_normals(&mut self) {
        let mut normals = vec![Vec3::ZERO; self.vertices.len()];
        for tri in self.triangles() {
            let (a, b, c) = (
                self.vertices[tri.0 as usize].position,
                self.vertices[tri.1 as usize].position,
                self.vertices[tri.2 as usize].position,
            );
            let n = (b - a).cross(c - a);
            normals[tri.0 as usize] += n;
            normals[tri.1 as usize] += n;
            normals[tri.2 as usize] += n;
        }
        for (v, n) in self.vertices.iter_mut().zip(normals.iter()) {
            v.normal = n.normalize();
        }
    }
}
