//! Normal mapping (roadmap M3-44): perturb a surface normal by a tangent-space
//! normal sampled from a normal map.

use nova3d_math::Vec3;

/// `ts_normal` is the tangent-space normal already unpacked to `[-1, 1]`.
/// `tangent` and `bitangent` plus the geometric `normal` form the TBN basis.
pub fn perturb_normal(normal: Vec3, tangent: Vec3, bitangent: Vec3, ts_normal: Vec3) -> Vec3 {
    (tangent * ts_normal.x + bitangent * ts_normal.y + normal * ts_normal.z).normalize()
}

/// Gram-Schmidt orthonormalization of a tangent against a normal, returning the
/// orthonormal tangent and the derived bitangent.
pub fn orthonormal_basis(normal: Vec3, tangent: Vec3) -> (Vec3, Vec3) {
    let n = normal.normalize();
    let t = (tangent - n * n.dot(tangent)).normalize();
    let b = n.cross(t);
    (t, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_normal_map_keeps_normal() {
        let n = Vec3::new(0.0, 1.0, 0.0);
        let (t, b) = orthonormal_basis(n, Vec3::new(1.0, 0.0, 0.0));
        // Flat tangent-space normal is (0,0,1) (Z aligned with the geometric normal).
        let out = perturb_normal(n, t, b, Vec3::new(0.0, 0.0, 1.0));
        assert!((out - n).length() < 1e-3);
    }

    #[test]
    fn output_is_unit_length() {
        let n = Vec3::new(0.0, 1.0, 0.0);
        let (t, b) = orthonormal_basis(n, Vec3::new(1.0, 0.0, 0.0));
        let out = perturb_normal(n, t, b, Vec3::new(0.6, 0.0, 0.8));
        assert!((out.length() - 1.0).abs() < 1e-3);
    }
}
