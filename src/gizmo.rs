//! Gizmos (roadmap M11-150): draw AABB outlines and world axes as debug lines.

use nova3d_render::debug_lines::DebugLines;
use nova3d_math::Vec3;

/// Add the 12 edges of an AABB to `lines`.
pub fn aabb(lines: &mut DebugLines, min: Vec3, max: Vec3, color: [u8; 4]) {
    let (x0, y0, z0) = (min.x, min.y, min.z);
    let (x1, y1, z1) = (max.x, max.y, max.z);
    let c = [
        Vec3::new(x0, y0, z0),
        Vec3::new(x1, y0, z0),
        Vec3::new(x1, y1, z0),
        Vec3::new(x0, y1, z0),
        Vec3::new(x0, y0, z1),
        Vec3::new(x1, y0, z1),
        Vec3::new(x1, y1, z1),
        Vec3::new(x0, y1, z1),
    ];
    let edges = [
        (0, 1),
        (1, 2),
        (2, 3),
        (3, 0), // bottom
        (4, 5),
        (5, 6),
        (6, 7),
        (7, 4), // top
        (0, 4),
        (1, 5),
        (2, 6),
        (3, 7), // posts
    ];
    for (a, b) in edges {
        lines.line(c[a], c[b], color);
    }
}

/// Add RGB world axes (X red, Y green, Z blue) at `origin` of length `size`.
pub fn axes(lines: &mut DebugLines, origin: Vec3, size: f32) {
    lines.line(origin, origin + Vec3::new(size, 0.0, 0.0), [255, 0, 0, 255]);
    lines.line(origin, origin + Vec3::new(0.0, size, 0.0), [0, 255, 0, 255]);
    lines.line(origin, origin + Vec3::new(0.0, 0.0, size), [0, 0, 255, 255]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aabb_adds_twelve_edges() {
        let mut l = DebugLines::new();
        aabb(
            &mut l,
            Vec3::ZERO,
            Vec3::new(1.0, 1.0, 1.0),
            [255, 255, 255, 255],
        );
        assert_eq!(l.segments.len(), 12);
    }

    #[test]
    fn axes_adds_three() {
        let mut l = DebugLines::new();
        axes(&mut l, Vec3::ZERO, 1.0);
        assert_eq!(l.segments.len(), 3);
    }
}
