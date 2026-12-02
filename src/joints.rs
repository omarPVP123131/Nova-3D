//! Distance constraints / joints (roadmap M9-124): iterative position-based
//! solvers for simple ragdolls, ropes and cloth.

use crate::math::Vec3;

/// Solve a distance constraint between two points. Returns corrected positions
/// that bring them to `rest_length` apart, scaled by `stiffness` in `[0, 1]`.
pub fn solve_distance(p0: Vec3, p1: Vec3, rest_length: f32, stiffness: f32) -> (Vec3, Vec3) {
    let delta = p1 - p0;
    let dist = delta.length();
    if dist < 1e-6 {
        return (p0, p1);
    }
    // Move each point by half the excess, toward each other.
    let diff = (dist - rest_length) / dist * stiffness * 0.5;
    let correction = delta * diff;
    (p0 + correction, p1 - correction)
}

/// Solve a chain of distance constraints (rope/ragdoll) for `iterations` passes.
/// Modifies `points` in place; `rest_lengths` has `points.len() - 1` entries.
pub fn solve_chain(points: &mut [Vec3], rest_lengths: &[f32], stiffness: f32, iterations: usize) {
    let n = points.len();
    for _ in 0..iterations {
        for i in 0..rest_lengths.len().min(n.saturating_sub(1)) {
            let (left, right) = points.split_at_mut(i + 1);
            let p0 = &mut left[i];
            let p1 = &mut right[0];
            let (np0, np1) = solve_distance(*p0, *p1, rest_lengths[i], stiffness);
            if i > 0 {
                *p0 = np0;
            }
            if i < n - 2 {
                *p1 = np1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_constraint_converges() {
        let p0 = Vec3::ZERO;
        let p1 = Vec3::new(3.0, 0.0, 0.0);
        let (np0, np1) = solve_distance(p0, p1, 2.0, 1.0);
        let d = (np1 - np0).length();
        assert!(
            (d - 2.0).abs() < 0.01,
            "must converge to rest length, got {d}"
        );
    }

    #[test]
    fn too_close_expands() {
        let p0 = Vec3::ZERO;
        let p1 = Vec3::new(0.5, 0.0, 0.0);
        let (np0, np1) = solve_distance(p0, p1, 2.0, 1.0);
        let d = (np1 - np0).length();
        assert!(
            (d - 2.0).abs() < 0.01,
            "must expand to rest length, got {d}"
        );
    }
}
