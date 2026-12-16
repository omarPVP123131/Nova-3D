//! Serialization / save-load (roadmap M8-111, M6-90).
//!
//! Compact binary save format for the gameplay-relevant subset of the world:
//! every entity with a `Name` + `Transform` is serialized losslessly and can be
//! restored into a fresh world. No external dependency.

use crate::ecs::World;
use crate::Transform;
use nova3d_math::{Quat, Vec3};

/// A named entity (used as the key for serialization).
#[derive(Clone, Debug, Default)]
pub struct Name(pub String);

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}
impl<'a> Reader<'a> {
    fn u32(&mut self) -> Result<u32, String> {
        if self.pos + 4 > self.bytes.len() {
            return Err("unexpected end of input (u32)".into());
        }
        let v = u32::from_le_bytes(self.bytes[self.pos..self.pos + 4].try_into().unwrap());
        self.pos += 4;
        Ok(v)
    }
    fn f32(&mut self) -> Result<f32, String> {
        if self.pos + 4 > self.bytes.len() {
            return Err("unexpected end of input (f32)".into());
        }
        let v = f32::from_le_bytes(self.bytes[self.pos..self.pos + 4].try_into().unwrap());
        self.pos += 4;
        Ok(v)
    }
    fn str(&mut self) -> Result<String, String> {
        let len = self.u32()? as usize;
        if self.pos + len > self.bytes.len() {
            return Err("unexpected end of input (str)".into());
        }
        let s = String::from_utf8(self.bytes[self.pos..self.pos + len].to_vec())
            .map_err(|e| e.to_string())?;
        self.pos += len;
        Ok(s)
    }
}

fn write_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}
fn write_f32(out: &mut Vec<u8>, v: f32) {
    out.extend_from_slice(&v.to_le_bytes());
}

/// Serialize every `(Name, Transform)` entity into a byte buffer.
pub fn serialize_world(world: &World) -> Vec<u8> {
    let entries: Vec<(String, Vec3, Quat, Vec3)> = world
        .query2::<Name, Transform>()
        .map(|(_, n, t)| (n.0.clone(), t.position, t.rotation, t.scale))
        .collect();

    let mut out = Vec::new();
    write_u32(&mut out, entries.len() as u32);
    for (name, pos, rot, scale) in entries {
        let nb = name.as_bytes();
        write_u32(&mut out, nb.len() as u32);
        out.extend_from_slice(nb);
        write_f32(&mut out, pos.x);
        write_f32(&mut out, pos.y);
        write_f32(&mut out, pos.z);
        write_f32(&mut out, rot.x);
        write_f32(&mut out, rot.y);
        write_f32(&mut out, rot.z);
        write_f32(&mut out, rot.w);
        write_f32(&mut out, scale.x);
        write_f32(&mut out, scale.y);
        write_f32(&mut out, scale.z);
    }
    out
}

/// Deserialize into a list of `(name, Transform)`.
pub fn deserialize(bytes: &[u8]) -> Result<Vec<(String, Transform)>, String> {
    let mut r = Reader { bytes, pos: 0 };
    let n = r.u32()? as usize;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let name = r.str()?;
        let pos = Vec3::new(r.f32()?, r.f32()?, r.f32()?);
        let rot = Quat {
            x: r.f32()?,
            y: r.f32()?,
            z: r.f32()?,
            w: r.f32()?,
        };
        let scale = Vec3::new(r.f32()?, r.f32()?, r.f32()?);
        out.push((
            name,
            Transform {
                position: pos,
                rotation: rot,
                scale,
            },
        ));
    }
    Ok(out)
}

/// Spawn `(Name, Transform)` entities from a buffer into `world`.
/// Returns the number of entities loaded.
pub fn load_into_world(world: &mut World, bytes: &[u8]) -> Result<usize, String> {
    let entries = deserialize(bytes)?;
    let n = entries.len();
    for (name, tf) in entries {
        world.spawn((Name(name), tf));
    }
    Ok(n)
}
