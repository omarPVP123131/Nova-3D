//! Asset validation (roadmap M5-78): sanity-check meshes for common issues.

use nova3d_core::mesh::Mesh;

#[derive(Clone, Debug)]
pub struct ValidationReport {
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
}

impl ValidationReport {
    pub fn is_ok(&self) -> bool {
        self.errors.is_empty()
    }
}

/// Validate a mesh: indices in bounds, normals are unit length, UVs in [0,1].
pub fn validate_mesh(mesh: &Mesh) -> ValidationReport {
    let mut warnings = Vec::new();
    let mut errors = Vec::new();

    for (i, &idx) in mesh.indices.iter().enumerate() {
        if idx as usize >= mesh.vertices.len() {
            errors.push(format!(
                "index {idx} at position {i} out of bounds ({} vertices)",
                mesh.vertices.len()
            ));
        }
    }

    for (i, v) in mesh.vertices.iter().enumerate() {
        let nlen = v.normal.length();
        if nlen > 1e-3 && (nlen - 1.0).abs() > 0.1 {
            warnings.push(format!("vertex {i}: normal not unit length ({nlen:.3})"));
        }
        if v.uv.x < -0.001 || v.uv.x > 1.001 || v.uv.y < -0.001 || v.uv.y > 1.001 {
            warnings.push(format!(
                "vertex {i}: UV out of [0,1]: ({}, {})",
                v.uv.x, v.uv.y
            ));
        }
    }

    ValidationReport { warnings, errors }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nova3d_core::primitives;

    #[test]
    fn valid_cube_passes() {
        let mesh = primitives::cube(1.0);
        let r = validate_mesh(&mesh);
        assert!(r.is_ok(), "errors: {:?}", r.errors);
    }

    #[test]
    fn bad_index_detected() {
        let mut mesh = primitives::cube(1.0);
        mesh.indices[0] = 999;
        let r = validate_mesh(&mesh);
        assert!(!r.is_ok());
    }
}
