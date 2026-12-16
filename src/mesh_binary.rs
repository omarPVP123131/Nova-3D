//! Own binary mesh format `.nova` (roadmap M5-69): compact save/load of a mesh.

use nova3d_math::{Vec2, Vec3};
use nova3d_core::mesh::{Mesh, Vertex};

fn wu32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}
fn wf32(out: &mut Vec<u8>, v: f32) {
    out.extend_from_slice(&v.to_le_bytes());
}
fn ru32(b: &[u8], pos: &mut usize) -> Result<u32, String> {
    if *pos + 4 > b.len() {
        return Err("eof".into());
    }
    let v = u32::from_le_bytes(b[*pos..*pos + 4].try_into().unwrap());
    *pos += 4;
    Ok(v)
}
fn rf32(b: &[u8], pos: &mut usize) -> Result<f32, String> {
    if *pos + 4 > b.len() {
        return Err("eof".into());
    }
    let v = f32::from_le_bytes(b[*pos..*pos + 4].try_into().unwrap());
    *pos += 4;
    Ok(v)
}

/// Serialize a mesh to bytes.
pub fn save(mesh: &Mesh) -> Vec<u8> {
    let mut out = Vec::new();
    wu32(&mut out, mesh.vertices.len() as u32);
    for v in &mesh.vertices {
        wf32(&mut out, v.position.x);
        wf32(&mut out, v.position.y);
        wf32(&mut out, v.position.z);
        wf32(&mut out, v.normal.x);
        wf32(&mut out, v.normal.y);
        wf32(&mut out, v.normal.z);
        wf32(&mut out, v.uv.x);
        wf32(&mut out, v.uv.y);
    }
    wu32(&mut out, mesh.indices.len() as u32);
    for &i in &mesh.indices {
        wu32(&mut out, i);
    }
    out
}

/// Deserialize a mesh from bytes.
pub fn load(bytes: &[u8]) -> Result<Mesh, String> {
    let mut p = 0;
    let vn = ru32(bytes, &mut p)? as usize;
    let mut verts = Vec::with_capacity(vn);
    for _ in 0..vn {
        let position = Vec3::new(
            rf32(bytes, &mut p)?,
            rf32(bytes, &mut p)?,
            rf32(bytes, &mut p)?,
        );
        let normal = Vec3::new(
            rf32(bytes, &mut p)?,
            rf32(bytes, &mut p)?,
            rf32(bytes, &mut p)?,
        );
        let uv = Vec2::new(rf32(bytes, &mut p)?, rf32(bytes, &mut p)?);
        verts.push(Vertex::new(position, normal, uv));
    }
    let inum = ru32(bytes, &mut p)? as usize;
    let mut indices = Vec::with_capacity(inum);
    for _ in 0..inum {
        indices.push(ru32(bytes, &mut p)?);
    }
    Ok(Mesh::new(verts, indices))
}

#[cfg(test)]
mod tests {
    use super::*;
    use nova3d_core::primitives;

    #[test]
    fn round_trip() {
        let m = primitives::cube(1.5);
        let bytes = save(&m);
        let m2 = load(&bytes).unwrap();
        assert_eq!(m.vertices.len(), m2.vertices.len());
        assert_eq!(m.indices, m2.indices);
        assert_eq!(m2.vertices[0].position, m.vertices[0].position);
    }
}
