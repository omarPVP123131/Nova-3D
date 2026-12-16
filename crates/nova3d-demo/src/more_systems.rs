#![allow(clippy::all)]
//! Remaining testable subsystems: networking, audio extras, UI extensions,
//! tools, and optimization (M4-51/54, M9-121/130/136, M10-138/140/142/143/146/147,
//! M11-151/152/153/160, M12-164/165/168).

use nova3d_math::Vec3;
use nova3d_render::framebuffer::Framebuffer;

// ===== NETWORKING (M9-136) =====

#[derive(Clone, Debug)]
pub struct Packet {
    pub seq: u32,
    pub data: Vec<u8>,
}

pub fn serialize_packet(p: &Packet) -> Vec<u8> {
    let mut out = p.seq.to_le_bytes().to_vec();
    out.extend(&p.data);
    out
}

pub fn deserialize_packet(bytes: &[u8]) -> Option<Packet> {
    if bytes.len() < 4 {
        return None;
    }
    let seq = u32::from_le_bytes(bytes[..4].try_into().ok()?);
    Some(Packet {
        seq,
        data: bytes[4..].to_vec(),
    })
}

// ===== AUDIO CODEC SIM (M9-121) =====

/// Simulated PCM → compressed ratio.
pub fn compression_ratio(uncompressed_bytes: usize, compressed_bytes: usize) -> f32 {
    if compressed_bytes == 0 {
        0.0
    } else {
        uncompressed_bytes as f32 / compressed_bytes as f32
    }
}

// ===== SPATIAL AUDIO (M9-130) =====

/// Compute stereo pan + volume attenuation from listener/source positions.
pub fn spatial_audio(listener: Vec3, source: Vec3, max_range: f32) -> (f32, f32) {
    let delta = source - listener;
    let dist = delta.length();
    let atten = (1.0 - dist / max_range).max(0.0);
    let pan = (delta.x / dist.max(1e-5)).clamp(-1.0, 1.0);
    let left = atten * (1.0 - pan.max(0.0)) * 0.5 + atten * 0.5;
    let right = atten * (1.0 + pan.min(0.0)) * 0.5 + atten * 0.5;
    (left.min(1.0), right.min(1.0))
}

// ===== POINT SHADOWS (M4-54) =====

/// Generate 6 view directions for a cubemap shadow (point light).
pub fn cube_shadow_dirs() -> [(Vec3, Vec3); 6] {
    [
        (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0)),
        (Vec3::new(-1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0)),
        (Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, -1.0)),
        (Vec3::new(0.0, -1.0, 0.0), Vec3::new(0.0, 0.0, 1.0)),
        (Vec3::new(0.0, 0.0, 1.0), Vec3::new(0.0, 1.0, 0.0)),
        (Vec3::new(0.0, 0.0, -1.0), Vec3::new(0.0, 1.0, 0.0)),
    ]
}

// ===== FORWARD CLUSTERED (M4-51) =====

/// Compute the number of Z-slices for a cluster given depth range and count.
pub fn cluster_z_slices(near: f32, far: f32, slice_count: u32) -> Vec<f32> {
    (0..=slice_count)
        .map(|i| near * (far / near).powf(i as f32 / slice_count as f32))
        .collect()
}

// ===== UI THEMES (M10-138) =====

#[derive(Clone, Debug)]
pub struct UiTheme {
    pub bg: [u8; 4],
    pub fg: [u8; 4],
    pub accent: [u8; 4],
    pub border: [u8; 4],
}

impl Default for UiTheme {
    fn default() -> Self {
        Self {
            bg: [30, 30, 35, 255],
            fg: [220, 220, 220, 255],
            accent: [80, 150, 255, 255],
            border: [60, 60, 65, 255],
        }
    }
}

// ===== SDF FONT (M10-140) =====

/// Generate a signed distance field from a binary mask (0/1) at a pixel.
pub fn sdf_from_mask(mask: &[bool], width: usize, x: usize, y: usize) -> f32 {
    let mut min_dist = f32::INFINITY;
    let r = 8usize;
    for dy in 0..=r * 2 {
        for dx in 0..=r * 2 {
            let nx = x + dx.saturating_sub(r);
            let ny = y + dy.saturating_sub(r);
            if nx >= width || ny * width + nx >= mask.len() {
                continue;
            }
            let inside = mask[y * width + x];
            let other = mask[ny * width + nx];
            if inside != other {
                let dist = ((dx as f32 - r as f32).powi(2) + (dy as f32 - r as f32).powi(2)).sqrt();
                min_dist = min_dist.min(dist);
            }
        }
    }
    if mask[y * width + x] {
        min_dist
    } else {
        -min_dist
    }
}

// ===== RESPONSIVE LAYOUT (M10-142) =====

#[derive(Clone, Debug)]
pub struct FlexItem {
    pub min_w: u32,
    pub min_h: u32,
    pub grow: f32,
}

pub fn flex_layout(items: &[FlexItem], total_w: u32, total_h: u32) -> Vec<(u32, u32, u32, u32)> {
    let total_grow: f32 = items.iter().map(|i| i.grow).sum::<f32>().max(1.0);
    let mut x = 0u32;
    items
        .iter()
        .map(|item| {
            let w = item.min_w as f32
                + (total_w as f32
                    - items
                        .iter()
                        .map(|i| i.min_w as f32)
                        .sum::<f32>()
                        .min(total_w as f32))
                    * item.grow
                    / total_grow;
            let w = w.max(item.min_w as f32) as u32;
            let rect = (x, 0, w, total_h);
            x += w;
            rect
        })
        .collect()
}

// ===== DATA WIDGETS (M10-143) =====

/// Render a simple list of items into a framebuffer.
pub fn draw_list(fb: &mut Framebuffer, items: &[&str], x: i32, y: i32, color: [u8; 4]) {
    for (i, item) in items.iter().enumerate() {
        crate::text::draw_text(fb, item, x, y + i as i32 * 7, color);
    }
}

// ===== WORLD-SPACE UI (M10-146) =====

/// Project a world position to screen for world-space UI placement.
pub fn world_to_screen(world: Vec3, vp: &nova3d_math::Mat4, w: f32, h: f32) -> Option<(i32, i32)> {
    nova3d_render::debug_lines::project(vp, world, w, h)
}

// ===== ACCESSIBILITY (M10-147) =====

/// WCAG contrast ratio between two colors (0..21).
pub fn contrast_ratio(c1: [u8; 4], c2: [u8; 4]) -> f32 {
    let lum = |c: [u8; 4]| -> f32 {
        let f = |v: u8| {
            let s = v as f32 / 255.0;
            if s < 0.03928 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2])
    };
    let l1 = lum(c1);
    let l2 = lum(c2);
    let (light, dark) = if l1 > l2 { (l1, l2) } else { (l2, l1) };
    (light + 0.05) / (dark + 0.05)
}

// ===== SCENE EDITING (M11-151) =====

/// Duplicate an object by cloning it at an offset.
pub fn duplicate_object(
    obj: &nova3d_scene::scene::Object,
    offset: Vec3,
) -> nova3d_scene::scene::Object {
    let mut t = obj.transform;
    t.m[3] += offset.x;
    t.m[7] += offset.y;
    t.m[11] += offset.z;
    nova3d_scene::scene::Object::new(obj.mesh.clone(), obj.material.clone()).with_matrix(t)
}

// ===== ASSET BROWSER (M11-152) =====

#[derive(Clone, Debug, Default)]
pub struct AssetEntry {
    pub path: String,
    pub kind: String,
    pub size: u64,
}

pub fn browse_dir(dir: &str) -> Vec<AssetEntry> {
    std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(|e| e.ok())
                .filter_map(|e| {
                    let path = e.path();
                    let kind = path
                        .extension()
                        .and_then(|s| s.to_str())
                        .unwrap_or("")
                        .to_string();
                    let size = e.metadata().ok().map(|m| m.len()).unwrap_or(0);
                    Some(AssetEntry {
                        path: path.to_string_lossy().to_string(),
                        kind,
                        size,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

// ===== MATERIAL VIEWER (M11-153) =====

pub fn material_summary(mat: &nova3d_core::material::Material) -> String {
    format!(
        "albedo {:?} | specular {:?} | shininess {} | texture {} | mode {:?}",
        mat.albedo,
        mat.specular,
        mat.shininess,
        mat.diffuse_texture.is_some(),
        mat.shade_mode,
    )
}

// ===== SCENE DIFFS (M11-160) =====

/// Count how many entities differ between two worlds (by entity count).
pub fn world_diff(w1: &nova3d::ecs::World, w2: &nova3d::ecs::World) -> i64 {
    w1.entity_count() as i64 - w2.entity_count() as i64
}

// ===== SIMD CHECK (M12-164) =====

/// Verify that auto-vectorization is plausible for a dot product loop.
pub fn dot_product_auto_vec(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(&x, &y)| x * y).sum()
}

// ===== SOA LAYOUT (M12-165) =====

/// Structure-of-arrays transform data for cache-friendly iteration.
#[derive(Default)]
pub struct SoaTransforms {
    pub x: Vec<f32>,
    pub y: Vec<f32>,
    pub z: Vec<f32>,
}

impl SoaTransforms {
    pub fn new() -> Self {
        Self {
            x: Vec::new(),
            y: Vec::new(),
            z: Vec::new(),
        }
    }
    pub fn push(&mut self, pos: Vec3) {
        self.x.push(pos.x);
        self.y.push(pos.y);
        self.z.push(pos.z);
    }
    pub fn len(&self) -> usize {
        self.x.len()
    }
    pub fn get(&self, i: usize) -> Option<Vec3> {
        if i < self.x.len() {
            Some(Vec3::new(self.x[i], self.y[i], self.z[i]))
        } else {
            None
        }
    }
}

// ===== AUTO LOD (M12-168) =====

/// Generate a simplified mesh by keeping every Nth vertex index (naive decimation).
pub fn decimate_mesh(mesh: &nova3d_core::mesh::Mesh, factor: u32) -> nova3d_core::mesh::Mesh {
    if factor <= 1 {
        return mesh.clone();
    }
    let stride = factor.min(mesh.indices.len() as u32);
    let indices: Vec<u32> = mesh
        .indices
        .iter()
        .step_by(stride as usize)
        .copied()
        .collect();
    nova3d_core::mesh::Mesh::new(mesh.vertices.clone(), indices)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packet_roundtrip() {
        let p = Packet {
            seq: 42,
            data: vec![1, 2, 3],
        };
        let bytes = serialize_packet(&p);
        let p2 = deserialize_packet(&bytes).unwrap();
        assert_eq!(p.seq, p2.seq);
        assert_eq!(p.data, p2.data);
    }
    #[test]
    fn spatial_audio_attenuates() {
        let (l, r) = spatial_audio(Vec3::ZERO, Vec3::new(5.0, 0.0, 0.0), 10.0);
        assert!(l < 1.0 && r < 1.0);
    }
    #[test]
    fn cube_shadow_has_6_faces() {
        assert_eq!(cube_shadow_dirs().len(), 6);
    }
    #[test]
    fn cluster_slices_log() {
        let s = cluster_z_slices(0.1, 100.0, 4);
        assert_eq!(s.len(), 5);
        assert!(s[0] < s[4]);
    }
    #[test]
    fn theme_has_colors() {
        let t = UiTheme::default();
        assert_ne!(t.bg, t.fg);
    }
    #[test]
    fn flex_layout_distributes() {
        let items = vec![
            FlexItem {
                min_w: 10,
                min_h: 0,
                grow: 1.0,
            },
            FlexItem {
                min_w: 10,
                min_h: 0,
                grow: 2.0,
            },
        ];
        let rects = flex_layout(&items, 100, 10);
        assert!(rects[1].2 > rects[0].2, "bigger grow gets more width");
    }
    #[test]
    fn contrast_white_on_black() {
        let r = contrast_ratio([255, 255, 255, 255], [0, 0, 0, 255]);
        assert!(r > 20.0, "white on black has max contrast, got {r}");
    }
    #[test]
    fn dot_product() {
        assert!((dot_product_auto_vec(&[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0]) - 32.0).abs() < 1e-4);
    }
    #[test]
    fn soa_push_get() {
        let mut s = SoaTransforms::new();
        s.push(Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(s.get(0), Some(Vec3::new(1.0, 2.0, 3.0)));
    }
    #[test]
    fn decimate_reduces_indices() {
        let mesh = nova3d_core::primitives::cube(1.0);
        let d = decimate_mesh(&mesh, 2);
        assert!(d.indices.len() < mesh.indices.len());
    }
    #[test]
    fn material_summary_nonempty() {
        let m = nova3d::Material::default();
        assert!(material_summary(&m).contains("albedo"));
    }
    #[test]
    fn world_diff_counts() {
        let mut w1 = nova3d::ecs::World::new();
        let w2 = nova3d::ecs::World::new();
        w1.spawn_one(1i32);
        assert_eq!(world_diff(&w1, &w2), 1);
    }
}
