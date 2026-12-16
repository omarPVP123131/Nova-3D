//! A small Wavefront OBJ importer.
//!
//! Supports `v`, `vt`, `vn` and polygonal `f` (n-gons are fan-triangulated).
//! Vertex normals are recomputed automatically when the file omits them.

use nova3d_math::{Vec2, Vec3};
use nova3d_core::mesh::{Mesh, Vertex};
use std::path::Path;

/// Parse an OBJ file from disk into a [`Mesh`].
pub fn load<P: AsRef<Path>>(path: P) -> Result<Mesh, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    parse(&text)
}

pub fn parse(text: &str) -> Result<Mesh, String> {
    let mut positions: Vec<Vec3> = Vec::new();
    let mut texcoords: Vec<Vec2> = Vec::new();
    let mut normals: Vec<Vec3> = Vec::new();
    let mut vertices: Vec<Vertex> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    let mut has_normals = false;

    for (lineno, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut it = line.split_whitespace();
        let kind = match it.next() {
            Some(k) => k,
            None => continue,
        };

        let toks: Vec<&str> = it.collect();

        match kind {
            "v" => {
                if toks.len() < 3 {
                    return Err(format!("line {lineno}: bad vertex"));
                }
                let p: Vec<f32> = toks[..3]
                    .iter()
                    .map(|t| t.parse::<f32>())
                    .collect::<Result<_, _>>()
                    .map_err(|e| format!("line {lineno}: {e}"))?;
                positions.push(Vec3::new(p[0], p[1], p[2]));
            }
            "vt" => {
                let u = toks
                    .first()
                    .and_then(|t| t.parse::<f32>().ok())
                    .unwrap_or(0.0);
                let v = toks
                    .get(1)
                    .and_then(|t| t.parse::<f32>().ok())
                    .unwrap_or(0.0);
                texcoords.push(Vec2::new(u, v));
            }
            "vn" => {
                if toks.len() >= 3 {
                    let n: Vec<f32> = toks[..3]
                        .iter()
                        .map(|t| t.parse::<f32>())
                        .collect::<Result<_, _>>()
                        .map_err(|e| format!("line {lineno}: {e}"))?;
                    normals.push(Vec3::new(n[0], n[1], n[2]).normalize());
                }
            }
            "f" => {
                // Each face vertex: "v", "v/vt", "v//vn", "v/vt/vn".
                let mut face_idx: Vec<u32> = Vec::with_capacity(toks.len());
                for fv in toks {
                    let parts: Vec<&str> = fv.split('/').collect();
                    let pidx = resolve(parts.first(), positions.len())?;
                    let tidx = parts.get(1).filter(|s| !s.is_empty()).and_then(|s| {
                        s.parse::<i32>()
                            .ok()
                            .map(|i| resolve_idx(i, texcoords.len()))
                    });
                    let nidx = parts
                        .get(2)
                        .filter(|s| !s.is_empty())
                        .and_then(|s| s.parse::<i32>().ok().map(|i| resolve_idx(i, normals.len())));

                    let uv = tidx
                        .and_then(|i| texcoords.get(i).copied())
                        .unwrap_or(Vec2::ZERO);
                    let normal = nidx
                        .and_then(|i| {
                            has_normals = true;
                            normals.get(i).copied()
                        })
                        .unwrap_or(Vec3::ZERO);

                    vertices.push(Vertex::new(positions[pidx], normal, uv));
                    face_idx.push((vertices.len() - 1) as u32);
                }

                // Fan triangulation of the n-gon.
                if face_idx.len() >= 3 {
                    for i in 1..face_idx.len() - 1 {
                        indices.push(face_idx[0]);
                        indices.push(face_idx[i]);
                        indices.push(face_idx[i + 1]);
                    }
                }
            }
            _ => {} // ignore o, g, mtllib, s, usemtl, ...
        }
    }

    let mut mesh = Mesh::new(vertices, indices);
    if !has_normals {
        mesh.compute_normals();
    }
    Ok(mesh)
}

fn resolve(s: Option<&&str>, len: usize) -> Result<usize, String> {
    let raw = s.ok_or_else(|| "missing face index".to_string())?;
    let i: i32 = raw.parse().map_err(|_| "bad face index".to_string())?;
    let index = resolve_idx(i, len);
    if index >= len {
        return Err(format!(
            "face vertex index {i} out of bounds for {len} positions"
        ));
    }
    Ok(index)
}

fn resolve_idx(i: i32, len: usize) -> usize {
    // OBJ indices are 1-based, or negative relative to the end. Zero is invalid.
    // Widen before arithmetic to avoid overflow for inputs such as i32::MIN.
    let index = if i < 0 {
        (len as i64) + i as i64
    } else {
        i as i64 - 1
    };
    if index < 0 || index >= len as i64 {
        usize::MAX
    } else {
        index as usize
    }
}

/// Recenter a mesh at the origin and uniformly scale it to fit inside a cube
/// of the given half-size. Handy for dropping arbitrary models into a scene.
pub fn normalize_to_unit(mesh: &mut Mesh, half_size: f32) {
    if mesh.vertices.is_empty() {
        return;
    }
    let mut min = mesh.vertices[0].position;
    let mut max = mesh.vertices[0].position;
    for v in &mesh.vertices {
        min = min.min(v.position);
        max = max.max(v.position);
    }
    let center = (min + max) * 0.5;
    let extents = max - min;
    let max_ext = extents.x.max(extents.y).max(extents.z).max(1e-9);
    let scale = (2.0 * half_size) / max_ext;
    for v in &mut mesh.vertices {
        v.position = (v.position - center) * scale;
    }
}
