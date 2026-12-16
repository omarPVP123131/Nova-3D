//! Reference-only screen-space top-left mask model. Not a production renderer.
//! Uses Nova's CPU clipper; a match therefore does not validate GPU clipping.
#![allow(dead_code)]
use nova3d::clip::{clip_triangle, ClipVertex};
use nova3d::math::{Vec2, Vec3, Vec4};
use nova3d::rasterizer::project;
use nova3d::{Camera, Color, Object};

#[derive(Clone, Copy, Debug)]
pub struct Triangle {
    pub p: [(f64, f64); 3],
    pub d: [f64; 3],
    pub object: usize,
    pub triangle: usize,
}
fn edge(a: (f64, f64), b: (f64, f64), p: (f64, f64)) -> f64 {
    (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0)
}
fn topleft(a: (f64, f64), b: (f64, f64)) -> bool {
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    dy < 0. || (dy == 0. && dx > 0.)
}
impl Triangle {
    pub fn new(
        mut p: [(f64, f64); 3],
        mut d: [f64; 3],
        object: usize,
        triangle: usize,
        quant: bool,
    ) -> Option<Self> {
        if quant {
            for a in &mut p {
                a.0 = (a.0 * 256.).round_ties_even() / 256.;
                a.1 = (a.1 * 256.).round_ties_even() / 256.;
            }
        }
        let area = edge(p[0], p[1], p[2]);
        if !area.is_finite() || area.abs() < 1e-10 {
            return None;
        }
        if area < 0. {
            p.swap(1, 2);
            d.swap(1, 2);
        }
        Some(Self {
            p,
            d,
            object,
            triangle,
        })
    }
    /// Interpolated candidate depth only for a covered pixel, not a full GPU simulation.
    pub fn sample(&self, x: usize, y: usize) -> Option<f64> {
        let q = (x as f64 + 0.5, y as f64 + 0.5);
        let mut es = [0.; 3];
        for (i, e) in es.iter_mut().enumerate() {
            let a = self.p[i];
            let b = self.p[(i + 1) % 3];
            *e = edge(a, b, q);
            if *e < 0. || (*e == 0. && !topleft(a, b)) {
                return None;
            }
        }
        let area = edge(self.p[0], self.p[1], self.p[2]);
        // opposite edge (1,2) is weight zero, (2,0) weight one, etc.
        let z = (es[1] * self.d[0] + es[2] * self.d[1] + es[0] * self.d[2]) / area;
        if (0.0..1.0).contains(&z) {
            Some(z)
        } else {
            None
        }
    }
}
/// Project the actual object vertices via the engine camera and clipper. Snapping,
/// depth bias, culling and multisampling intentionally not modeled.
pub fn project_object(
    obj: &Object,
    cam: &Camera,
    w: u32,
    h: u32,
    oid: usize,
    quant: bool,
) -> Vec<Triangle> {
    let vp = cam.view_projection();
    let mut out = Vec::new();
    for (tid, (a, b, c)) in obj.mesh.triangles().enumerate() {
        let vs = [a, b, c].map(|i| {
            let v = obj.mesh.vertices[i as usize];
            let wp = obj.transform.transform_point(v.position);
            ClipVertex {
                clip: vp.transform_vec4(Vec4::from_vec3(wp, 1.)),
                world_pos: wp,
                normal: Vec3::ZERO,
                uv: Vec2::ZERO,
                color: Color::WHITE,
            }
        });
        let poly = clip_triangle(vs[0], vs[1], vs[2]);
        for i in 1..poly.len().saturating_sub(1) {
            let v = [
                project(&poly[0], w as f32, h as f32),
                project(&poly[i], w as f32, h as f32),
                project(&poly[i + 1], w as f32, h as f32),
            ];
            let p = v.map(|v| (f64::from(v.sx), f64::from(v.sy)));
            let d = v.map(|v| f64::from(v.depth));
            if let Some(t) = Triangle::new(p, d, oid, tid, quant) {
                out.push(t);
            }
        }
    }
    out
}
pub fn winner(tris: &[Triangle], x: usize, y: usize) -> Option<(usize, usize, f64)> {
    let mut best = None;
    let mut z = 1.;
    for t in tris {
        if let Some(d) = t.sample(x, y) {
            if d < z {
                z = d;
                best = Some((t.object, t.triangle, d));
            }
        }
    }
    best
}
