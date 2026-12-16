#![allow(clippy::all, unused_imports, dead_code)]
//! glTF 2.0 importer (roadmap M5-70): minimal binary `.glb` parser supporting
//! positions, normals, UVs and triangle indices. Handles the most common
//! single-mesh `.glb` files exported by Blender, etc.

use nova3d_core::mesh::{Mesh, Vertex};
use nova3d_math::Vec2;
use std::path::Path;

/// Load a `.glb` (binary glTF) file.
pub fn load_glb<P: AsRef<Path>>(path: P) -> Result<Mesh, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    parse_glb(&bytes)
}

/// Parse `.glb` binary data.
pub fn parse_glb(data: &[u8]) -> Result<Mesh, String> {
    // GLB header: magic(4) + version(4) + length(4) = 12 bytes.
    if data.len() < 12 {
        return Err("file too small for GLB header".into());
    }
    let magic = u32::from_le_bytes(data[0..4].try_into().unwrap());
    if magic != 0x46546C67 {
        return Err("not a GLB file (bad magic)".into());
    }

    // Chunk 0 (JSON) and chunk 1 (BIN). Each chunk: length(4) + type(4) + data.
    let mut offset = 12;

    // JSON chunk.
    if offset + 8 > data.len() {
        return Err("missing JSON chunk header".into());
    }
    let json_len = u32::from_le_bytes(data[offset..offset + 4].try_into().unwrap()) as usize;
    offset += 8; // skip length + type
    if offset + json_len > data.len() {
        return Err("JSON chunk truncated".into());
    }
    let json_str = std::str::from_utf8(&data[offset..offset + json_len])
        .map_err(|e| format!("JSON parse: {e}"))?;
    offset += json_len;
    // Pad to 4-byte alignment.
    offset = (offset + 3) & !3;

    // BIN chunk.
    if offset + 8 > data.len() {
        return Err("missing BIN chunk header".into());
    }
    let bin_len = u32::from_le_bytes(data[offset..offset + 4].try_into().unwrap()) as usize;
    offset += 8;
    if offset + bin_len > data.len() {
        return Err("BIN chunk truncated".into());
    }
    let bin = &data[offset..offset + bin_len];

    // Minimal JSON extraction: find attribute accessors.
    let json: serde_lite::Json = serde_lite::parse(json_str)?;
    extract_mesh(&json, bin)
}

/// Lightweight JSON value extraction (no external dependency).
mod serde_lite {
    pub struct Json {
        map: std::collections::HashMap<String, Json>,
        arr: Vec<Json>,
        str_val: Option<String>,
        num_val: Option<f64>,
    }

    impl Json {
        pub fn get(&self, key: &str) -> Option<&Json> {
            self.map.get(key)
        }
        pub fn as_str(&self) -> Option<&str> {
            self.str_val.as_deref()
        }
        pub fn as_f64(&self) -> Option<f64> {
            self.num_val
        }
        pub fn as_array(&self) -> Option<&[Json]> {
            Some(&self.arr)
        }
    }

    pub fn parse(s: &str) -> Result<Json, String> {
        let mut chars = s.chars().peekable();
        let val = parse_value(&mut chars)?;
        Ok(val)
    }

    fn skip_ws(chars: &mut std::iter::Peekable<std::str::Chars>) {
        while let Some(&c) = chars.peek() {
            if c.is_whitespace() {
                chars.next();
            } else {
                break;
            }
        }
    }

    fn parse_value(chars: &mut std::iter::Peekable<std::str::Chars>) -> Result<Json, String> {
        skip_ws(chars);
        match chars.peek() {
            Some('{') => parse_object(chars),
            Some('[') => parse_array(chars),
            Some('"') => {
                let s = parse_string(chars)?;
                Ok(Json {
                    map: Default::default(),
                    arr: vec![],
                    str_val: Some(s),
                    num_val: None,
                })
            }
            Some(c) if c.is_ascii_digit() || *c == '-' => {
                let n = parse_number(chars)?;
                Ok(Json {
                    map: Default::default(),
                    arr: vec![],
                    str_val: None,
                    num_val: Some(n),
                })
            }
            _ => Err(format!("unexpected char: {:?}", chars.peek())),
        }
    }

    fn parse_object(chars: &mut std::iter::Peekable<std::str::Chars>) -> Result<Json, String> {
        chars.next(); // consume '{'
        let mut map = std::collections::HashMap::new();
        loop {
            skip_ws(chars);
            match chars.peek() {
                Some('}') => {
                    chars.next();
                    break;
                }
                Some('"') => {
                    let key = parse_string(chars)?;
                    skip_ws(chars);
                    if chars.next() != Some(':') {
                        return Err("expected ':'".into());
                    }
                    let val = parse_value(chars)?;
                    map.insert(key, val);
                    skip_ws(chars);
                    if chars.peek() == Some(&',') {
                        chars.next();
                    }
                }
                _ => return Err("expected '}' or '\"'".into()),
            }
        }
        Ok(Json {
            map,
            arr: vec![],
            str_val: None,
            num_val: None,
        })
    }

    fn parse_array(chars: &mut std::iter::Peekable<std::str::Chars>) -> Result<Json, String> {
        chars.next(); // consume '['
        let mut arr = Vec::new();
        loop {
            skip_ws(chars);
            match chars.peek() {
                Some(']') => {
                    chars.next();
                    break;
                }
                _ => {
                    let val = parse_value(chars)?;
                    arr.push(val);
                    skip_ws(chars);
                    if chars.peek() == Some(&',') {
                        chars.next();
                    }
                }
            }
        }
        Ok(Json {
            map: Default::default(),
            arr,
            str_val: None,
            num_val: None,
        })
    }

    fn parse_string(chars: &mut std::iter::Peekable<std::str::Chars>) -> Result<String, String> {
        chars.next(); // consume '"'
        let mut s = String::new();
        loop {
            match chars.next() {
                Some('"') => break,
                Some('\\') => match chars.next() {
                    Some('"') => s.push('"'),
                    Some('\\') => s.push('\\'),
                    Some('/') => s.push('/'),
                    Some('n') => s.push('\n'),
                    Some('t') => s.push('\t'),
                    Some(c) => {
                        s.push('\\');
                        s.push(c);
                    }
                    None => return Err("unterminated escape".into()),
                },
                Some(c) => s.push(c),
                None => return Err("unterminated string".into()),
            }
        }
        Ok(s)
    }

    fn parse_number(chars: &mut std::iter::Peekable<std::str::Chars>) -> Result<f64, String> {
        let mut s = String::new();
        while let Some(&c) = chars.peek() {
            if c.is_ascii_digit() || c == '-' || c == '+' || c == '.' || c == 'e' || c == 'E' {
                s.push(c);
                chars.next();
            } else {
                break;
            }
        }
        s.parse()
            .map_err(|e: std::num::ParseFloatError| e.to_string())
    }

    use std::collections::HashMap;
    use std::default::Default;
}

fn extract_mesh(json: &serde_lite::Json, bin: &[u8]) -> Result<Mesh, String> {
    // Extract accessors and bufferViews.
    let accessors = json
        .get("accessors")
        .and_then(|j| j.as_array())
        .ok_or("no accessors")?;
    let buffer_views = json
        .get("bufferViews")
        .and_then(|j| j.as_array())
        .ok_or("no bufferViews")?;

    // Read accessor by index: componentType, count, type, bufferView.
    let read_accessor = |idx: usize| -> Result<(usize, usize, String, usize, usize), String> {
        let acc = accessors.get(idx).ok_or("bad accessor index")?;
        let ct = acc
            .get("componentType")
            .and_then(|j| j.as_f64())
            .unwrap_or(5121.0) as usize;
        let count = acc.get("count").and_then(|j| j.as_f64()).unwrap_or(0.0) as usize;
        let ty = acc
            .get("type")
            .and_then(|j| j.as_str())
            .unwrap_or("SCALAR")
            .to_string();
        let bv = acc
            .get("bufferView")
            .and_then(|j| j.as_f64())
            .unwrap_or(0.0) as usize;
        let byte_offset = acc
            .get("byteOffset")
            .and_then(|j| j.as_f64())
            .unwrap_or(0.0) as usize;
        Ok((ct, count, ty, bv, byte_offset))
    };

    let read_buffer_view = |idx: usize| -> Result<(usize, usize), String> {
        let bv = buffer_views.get(idx).ok_or("bad bufferView index")?;
        let offset = bv.get("byteOffset").and_then(|j| j.as_f64()).unwrap_or(0.0) as usize;
        let length = bv.get("byteLength").and_then(|j| j.as_f64()).unwrap_or(0.0) as usize;
        Ok((offset, length))
    };

    let component_size = |ct: usize| -> usize {
        match ct {
            5120 => 1, // BYTE
            5121 => 1, // UNSIGNED_BYTE
            5122 => 2, // SHORT
            5123 => 2, // UNSIGNED_SHORT
            5125 => 4, // UNSIGNED_INT
            5126 => 4, // FLOAT
            _ => 4,
        }
    };

    let type_components = |ty: &str| -> usize {
        match ty {
            "SCALAR" => 1,
            "VEC2" => 2,
            "VEC3" => 3,
            "VEC4" => 4,
            _ => 1,
        }
    };

    // Find the first mesh's primitives.
    let meshes = json
        .get("meshes")
        .and_then(|j| j.as_array())
        .ok_or("no meshes")?;
    let first_mesh = meshes.first().ok_or("empty meshes array")?;
    let primitives = first_mesh
        .get("primitives")
        .and_then(|j| j.as_array())
        .ok_or("no primitives")?;
    let prim = primitives.first().ok_or("empty primitives")?;

    let attributes = prim.get("attributes").ok_or("no attributes")?;

    // Positions.
    let pos_acc_idx = attributes
        .get("POSITION")
        .and_then(|j| j.as_f64())
        .unwrap_or(0.0) as usize;
    let (pos_ct, pos_count, pos_ty, pos_bv, pos_bo) = read_accessor(pos_acc_idx)?;
    let (pos_off, _) = read_buffer_view(pos_bv)?;
    let pos_comp = component_size(pos_ct);
    let pos_ncomp = type_components(&pos_ty);
    let positions = read_floats(bin, pos_off + pos_bo, pos_count, pos_ncomp, pos_comp)?;

    // Normals (optional).
    let normals = if let Some(n) = attributes.get("NORMAL") {
        let nai = n.as_f64().unwrap_or(0.0) as usize;
        let (ct, count, ty, bv, bo) = read_accessor(nai)?;
        let (off, _len) = read_buffer_view(bv)?;
        let comp = component_size(ct);
        let ncomp = type_components(&ty);
        read_floats(bin, off + bo, count, ncomp, comp).ok()
    } else {
        None
    };

    // UVs (optional).
    let uvs = if let Some(u) = attributes.get("TEXCOORD_0") {
        let uai = u.as_f64().unwrap_or(0.0) as usize;
        let (ct, count, ty, bv, bo) = read_accessor(uai)?;
        let (off, _len) = read_buffer_view(bv)?;
        let comp = component_size(ct);
        let ncomp = type_components(&ty);
        read_floats(bin, off + bo, count, ncomp, comp).ok()
    } else {
        None
    };

    // Indices (optional — if missing, use sequential).
    let indices: Vec<u32> = if let Some(idx) = prim.get("indices") {
        let iai = idx.as_f64().unwrap_or(0.0) as usize;
        let (ct, count, ty, bv, bo) = read_accessor(iai)?;
        let (off, _len) = read_buffer_view(bv)?;
        let comp = component_size(ct);
        let ncomp = type_components(&ty);
        if ct == 5126 {
            // Float indices (rare) — convert.
            let floats = read_floats(bin, off + bo, count, ncomp, comp)?;
            floats.iter().map(|f| *f as u32).collect()
        } else {
            read_uints(bin, off + bo, count, comp)
        }
    } else {
        (0..pos_count as u32).collect()
    };

    // Build vertices.
    let mut vertices = Vec::with_capacity(pos_count);
    for i in 0..pos_count {
        let px = positions[i * 3];
        let py = positions[i * 3 + 1];
        let pz = positions[i * 3 + 2];
        let normal = normals
            .as_ref()
            .and_then(|n| {
                if i * 3 + 2 < n.len() {
                    Some(nova3d_math::Vec3::new(n[i * 3], n[i * 3 + 1], n[i * 3 + 2]))
                } else {
                    None
                }
            })
            .unwrap_or(nova3d_math::Vec3::UP);
        let uv = uvs
            .as_ref()
            .and_then(|u| {
                if i * 2 + 1 < u.len() {
                    Some(Vec2::new(u[i * 2], u[i * 2 + 1]))
                } else {
                    None
                }
            })
            .unwrap_or(Vec2::ZERO);
        vertices.push(Vertex::new(nova3d_math::Vec3::new(px, py, pz), normal, uv));
    }

    let mut mesh = Mesh::new(vertices, indices);
    if normals.is_none() {
        mesh.compute_normals();
    }
    Ok(mesh)
}

fn read_floats(
    bin: &[u8],
    offset: usize,
    count: usize,
    ncomp: usize,
    comp_size: usize,
) -> Result<Vec<f32>, String> {
    let stride = ncomp * comp_size;
    let total = count * ncomp;
    let mut out = Vec::with_capacity(total);
    for i in 0..count {
        let base = offset + i * stride;
        for c in 0..ncomp {
            let off = base + c * comp_size;
            if off + comp_size > bin.len() {
                return Err("buffer overrun reading floats".into());
            }
            let val = match comp_size {
                4 => {
                    let bytes: [u8; 4] = bin[off..off + 4].try_into().unwrap();
                    f32::from_le_bytes(bytes)
                }
                2 => {
                    let bytes: [u8; 2] = bin[off..off + 2].try_into().unwrap();
                    // Normalized short.
                    i16::from_le_bytes(bytes) as f32 / 32767.0
                }
                1 => bin[off] as f32 / 255.0,
                _ => 0.0,
            };
            out.push(val);
        }
    }
    Ok(out)
}

fn read_uints(bin: &[u8], offset: usize, count: usize, comp_size: usize) -> Vec<u32> {
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let off = offset + i * comp_size;
        if off + comp_size > bin.len() {
            break;
        }
        let val = match comp_size {
            1 => bin[off] as u32,
            2 => u16::from_le_bytes(bin[off..off + 2].try_into().unwrap()) as u32,
            4 => u32::from_le_bytes(bin[off..off + 4].try_into().unwrap()),
            _ => 0,
        };
        out.push(val);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_minimal_glb() {
        // Build a minimal GLB with a single triangle.
        // Positions: 3 verts × 3 floats = 36 bytes.
        let positions: Vec<f32> = vec![0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0];
        let pos_bytes: Vec<u8> = positions.iter().flat_map(|f| f.to_le_bytes()).collect();

        // JSON describing the structure.
        let json = format!(
            r#"{{"asset":{{"version":"2.0"}},"accessors":[{{"componentType":5126,"count":3,"type":"VEC3","bufferView":0}}],"bufferViews":[{{"buffer":0,"byteOffset":0,"byteLength":36}}],"meshes":[{{"primitives":[{{"attributes":{{"POSITION":0}}}}]}}],"buffers":[{{"byteLength":36}}]}}"#
        );

        // Assemble GLB.
        let json_bytes = json.as_bytes();
        let json_pad = (4 - (json_bytes.len() % 4)) % 4;
        let bin_pad = (4 - (pos_bytes.len() % 4)) % 4;

        let total_len = 12 + 8 + json_bytes.len() + json_pad + 8 + pos_bytes.len() + bin_pad;
        let mut glb = Vec::new();
        // Header.
        glb.extend_from_slice(&0x46546C67u32.to_le_bytes()); // magic "glTF"
        glb.extend_from_slice(&2u32.to_le_bytes()); // version
        glb.extend_from_slice(&(total_len as u32).to_le_bytes()); // length
                                                                  // JSON chunk.
        glb.extend_from_slice(&((json_bytes.len() + json_pad) as u32).to_le_bytes());
        glb.extend_from_slice(&0x4E4F534Au32.to_le_bytes()); // "JSON"
        glb.extend_from_slice(json_bytes);
        for _ in 0..json_pad {
            glb.push(0x20);
        } // pad with spaces
          // BIN chunk.
        glb.extend_from_slice(&((pos_bytes.len() + bin_pad) as u32).to_le_bytes());
        glb.extend_from_slice(&0x004E4942u32.to_le_bytes()); // "BIN\0"
        glb.extend_from_slice(&pos_bytes);
        for _ in 0..bin_pad {
            glb.push(0x00);
        }

        let mesh = parse_glb(&glb).unwrap();
        assert_eq!(mesh.vertices.len(), 3);
        assert_eq!(mesh.vertices[0].position, nova3d_math::Vec3::ZERO);
        assert_eq!(
            mesh.vertices[1].position,
            nova3d_math::Vec3::new(1.0, 0.0, 0.0)
        );
    }
}
