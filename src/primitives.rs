//! Procedural mesh generators so the engine renders without external assets.

use nova3d_math::PI;
use nova3d_math::{Vec2, Vec3};
use nova3d_core::mesh::{Mesh, Vertex};

/// An axis-aligned cube centered at the origin.
pub fn cube(size: f32) -> Mesh {
    let s = size * 0.5;
    let mut verts: Vec<Vertex> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    // Each face: [normal, [4 corners in CCW-from-outside order]].
    let faces: [(Vec3, [Vec3; 4]); 6] = [
        (
            Vec3::new(1.0, 0.0, 0.0),
            [
                Vec3::new(s, -s, s),
                Vec3::new(s, -s, -s),
                Vec3::new(s, s, -s),
                Vec3::new(s, s, s),
            ],
        ),
        (
            Vec3::new(-1.0, 0.0, 0.0),
            [
                Vec3::new(-s, -s, -s),
                Vec3::new(-s, -s, s),
                Vec3::new(-s, s, s),
                Vec3::new(-s, s, -s),
            ],
        ),
        (
            Vec3::new(0.0, 1.0, 0.0),
            [
                Vec3::new(-s, s, s),
                Vec3::new(s, s, s),
                Vec3::new(s, s, -s),
                Vec3::new(-s, s, -s),
            ],
        ),
        (
            Vec3::new(0.0, -1.0, 0.0),
            [
                Vec3::new(-s, -s, -s),
                Vec3::new(s, -s, -s),
                Vec3::new(s, -s, s),
                Vec3::new(-s, -s, s),
            ],
        ),
        (
            Vec3::new(0.0, 0.0, 1.0),
            [
                Vec3::new(-s, -s, s),
                Vec3::new(s, -s, s),
                Vec3::new(s, s, s),
                Vec3::new(-s, s, s),
            ],
        ),
        (
            Vec3::new(0.0, 0.0, -1.0),
            [
                Vec3::new(s, -s, -s),
                Vec3::new(-s, -s, -s),
                Vec3::new(-s, s, -s),
                Vec3::new(s, s, -s),
            ],
        ),
    ];

    let uvs = [
        Vec2::new(0.0, 0.0),
        Vec2::new(1.0, 0.0),
        Vec2::new(1.0, 1.0),
        Vec2::new(0.0, 1.0),
    ];

    for (normal, corners) in faces {
        let base = verts.len() as u32;
        for (i, &p) in corners.iter().enumerate() {
            verts.push(Vertex::new(p, normal, uvs[i]));
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    Mesh::new(verts, indices)
}

/// A UV sphere of the given radius.
pub fn sphere(radius: f32, slices: u32, stacks: u32) -> Mesh {
    let slices = slices.max(3);
    let stacks = stacks.max(2);
    let mut verts: Vec<Vertex> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    for stack in 0..=stacks {
        let v = stack as f32 / stacks as f32;
        let phi = v * PI;
        let (sin_phi, cos_phi) = phi.sin_cos();
        for slice in 0..=slices {
            let u = slice as f32 / slices as f32;
            let theta = u * 2.0 * PI;
            let (sin_t, cos_t) = theta.sin_cos();
            let n = Vec3::new(sin_phi * cos_t, cos_phi, sin_phi * sin_t);
            verts.push(Vertex::new(n * radius, n, Vec2::new(u, v)));
        }
    }

    let row = slices + 1;
    for stack in 0..stacks {
        for slice in 0..slices {
            let a = stack * row + slice;
            let b = a + row;
            indices.extend_from_slice(&[a, a + 1, b, b, a + 1, b + 1]);
        }
    }

    Mesh::new(verts, indices)
}

/// A flat ground plane on the XZ axis (normal +Y), centered at the origin.
pub fn plane(width: f32, depth: f32, div_x: u32, div_z: u32) -> Mesh {
    let div_x = div_x.max(1);
    let div_z = div_z.max(1);
    let mut verts: Vec<Vertex> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    let hw = width * 0.5;
    let hd = depth * 0.5;

    for iz in 0..=div_z {
        let z = -hd + (iz as f32 / div_z as f32) * depth;
        let v = iz as f32 / div_z as f32;
        for ix in 0..=div_x {
            let x = -hw + (ix as f32 / div_x as f32) * width;
            let u = ix as f32 / div_x as f32;
            verts.push(Vertex::new(
                Vec3::new(x, 0.0, z),
                Vec3::UP,
                Vec2::new(u * 4.0, v * 4.0),
            ));
        }
    }

    let row = div_x + 1;
    for iz in 0..div_z {
        for ix in 0..div_x {
            let a = iz * row + ix;
            let b = a + row;
            indices.extend_from_slice(&[a, b, a + 1, a + 1, b, b + 1]);
        }
    }

    Mesh::new(verts, indices)
}

/// A torus (donut) lying in the XZ plane.
pub fn torus(major: f32, minor: f32, segments: u32, sides: u32) -> Mesh {
    let segments = segments.max(3);
    let sides = sides.max(3);
    let mut verts: Vec<Vertex> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    for i in 0..segments {
        let u = i as f32 / segments as f32;
        let theta = u * 2.0 * PI;
        let center = Vec3::new(theta.cos(), 0.0, theta.sin()) * major;
        let tangent = Vec3::new(-theta.sin(), 0.0, theta.cos());
        for j in 0..sides {
            let vv = j as f32 / sides as f32;
            let phi = vv * 2.0 * PI;
            let (sp, cp) = phi.sin_cos();
            let normal = tangent * cp + Vec3::UP * sp;
            let pos = center + normal * minor;
            verts.push(Vertex::new(pos, normal, Vec2::new(u * 6.0, vv * 2.0)));
        }
    }

    for i in 0..segments {
        for j in 0..sides {
            let a = i * sides + j;
            let b = (i + 1) % segments * sides + j;
            let c = (i + 1) % segments * sides + (j + 1) % sides;
            let d = i * sides + (j + 1) % sides;
            indices.extend_from_slice(&[a, b, d, b, c, d]);
        }
    }

    Mesh::new(verts, indices)
}
