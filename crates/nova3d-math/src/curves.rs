//! Parametric curves (roadmap M1-17): Bézier and Catmull-Rom splines for
//! cameras, particles and animation paths.

use crate::math::Vec3;

/// Quadratic Bézier at `t` in `[0, 1]`.
pub fn bezier2(p0: Vec3, p1: Vec3, p2: Vec3, t: f32) -> Vec3 {
    let u = 1.0 - t;
    p0 * (u * u) + p1 * (2.0 * u * t) + p2 * (t * t)
}

/// Cubic Bézier at `t` in `[0, 1]`.
pub fn bezier3(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, t: f32) -> Vec3 {
    let u = 1.0 - t;
    let tt = t * t;
    let uu = u * u;
    p0 * (uu * u) + p1 * (3.0 * uu * t) + p2 * (3.0 * u * tt) + p3 * (tt * t)
}

/// Catmull-Rom spline through control points; interpolates between p1 and p2.
pub fn catmull_rom(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, t: f32) -> Vec3 {
    let t2 = t * t;
    let t3 = t2 * t;
    p0 * ((-0.5) * t3 + t2 - 0.5 * t)
        + p1 * (1.5 * t3 - 2.5 * t2 + 1.0)
        + p2 * ((-1.5) * t3 + 2.0 * t2 + 0.5 * t)
        + p3 * (0.5 * t3 - 0.5 * t2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bezier_endpoints() {
        let p0 = Vec3::ZERO;
        let p1 = Vec3::new(1.0, 2.0, 0.0);
        let p2 = Vec3::new(2.0, 0.0, 0.0);
        assert_eq!(bezier2(p0, p1, p2, 0.0), p0);
        assert_eq!(bezier2(p0, p1, p2, 1.0), p2);
    }

    #[test]
    fn catmull_rom_passes_through_control_points() {
        let p0 = Vec3::new(-1.0, 0.0, 0.0);
        let p1 = Vec3::new(0.0, 0.0, 0.0);
        let p2 = Vec3::new(1.0, 0.0, 0.0);
        let p3 = Vec3::new(2.0, 0.0, 0.0);
        assert_eq!(catmull_rom(p0, p1, p2, p3, 0.0), p1);
        assert_eq!(catmull_rom(p0, p1, p2, p3, 1.0), p2);
    }
}
