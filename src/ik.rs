//! Inverse kinematics (roadmap M9-126): a 2-bone IK solver in 3D.

use crate::math::Vec3;

/// Solve a 2-bone IK chain so the end-effector reaches `target`.
/// Returns the new middle-joint and end-effector positions.
/// `root` is fixed; `len1`/`len2` are bone lengths.
pub fn solve_two_bone(
    root: Vec3,
    _mid: Vec3,
    _end: Vec3,
    target: Vec3,
    len1: f32,
    len2: f32,
) -> (Vec3, Vec3) {
    let to_target = target - root;
    let dist = to_target.length();
    let dir = if dist > 1e-6 {
        to_target * (1.0 / dist)
    } else {
        Vec3::FORWARD
    };

    // Clamp target to reachable sphere.
    let max_reach = len1 + len2 - 1e-4;
    let min_reach = (len1 - len2).abs() + 1e-4;
    let d = dist.min(max_reach).max(min_reach);

    // Law of cosines: angle at root between dir and root->mid.
    let cos_a = ((len1 * len1 + d * d - len2 * len2) / (2.0 * len1 * d)).clamp(-1.0, 1.0);
    let sin_a = (1.0 - cos_a * cos_a).max(0.0).sqrt();

    // Pole vector defines the bend plane (default: up).
    let pole = Vec3::UP;
    let bend = {
        let perp = pole - dir * dir.dot(pole);
        if perp.length() < 1e-6 {
            Vec3::RIGHT
        } else {
            perp.normalize()
        }
    };

    // Mid joint direction: rotate dir by angle_a toward bend.
    let mid_dir = dir * cos_a + bend * sin_a;
    let new_mid = root + mid_dir * len1;
    let new_end = root + dir * d;

    (new_mid, new_end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn end_reaches_target_when_in_range() {
        let root = Vec3::ZERO;
        let mid = Vec3::new(0.0, 1.0, 0.0);
        let end = Vec3::new(0.0, 2.0, 0.0);
        let target = Vec3::new(1.0, 1.0, 0.0);
        let (_, new_end) = solve_two_bone(root, mid, end, target, 1.0, 1.0);
        assert!((new_end - target).length() < 0.1, "end must reach target");
    }

    #[test]
    fn clamps_when_unreachable() {
        let root = Vec3::ZERO;
        let mid = Vec3::new(0.0, 1.0, 0.0);
        let end = Vec3::new(0.0, 2.0, 0.0);
        let target = Vec3::new(0.0, 10.0, 0.0); // unreachable (max reach = 2)
        let (_, new_end) = solve_two_bone(root, mid, end, target, 1.0, 1.0);
        let dist = (new_end - root).length();
        assert!(dist <= 2.1, "must clamp to max reach, got dist {dist}");
    }

    #[test]
    fn bone_lengths_preserved() {
        let root = Vec3::ZERO;
        let mid = Vec3::new(0.0, 1.0, 0.0);
        let end = Vec3::new(0.0, 2.0, 0.0);
        let target = Vec3::new(0.8, 0.6, 0.0);
        let (new_mid, new_end) = solve_two_bone(root, mid, end, target, 1.0, 1.0);
        let d1 = (new_mid - root).length();
        let d2 = (new_end - new_mid).length();
        assert!((d1 - 1.0).abs() < 0.01, "bone 1 length must be 1, got {d1}");
        assert!((d2 - 1.0).abs() < 0.01, "bone 2 length must be 1, got {d2}");
    }
}
