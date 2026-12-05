//! Experimental, renderer-independent movement on a flat X/Z plane.
//!
//! A square footprint is swept against static axis-aligned rectangles, first
//! on X and then Z. This allows sliding but the travelled path is axis-ordered,
//! not a continuous diagonal sweep. Center bounds already include the desired
//! wall clearance. This does not integrate with `physics`/ECS or implement
//! height, gravity, slopes, moving obstacles, or initial-overlap recovery.

use crate::math::Vec3;

/// World-space rectangle ordered as [min_x, max_x, min_z, max_z].
pub type Rect = [f32; 4];

/// A borrowed static environment; bounds refer to the permitted center, not walls.
#[derive(Clone, Copy, Debug)]
pub struct FlatWorld<'a> {
    bounds: Rect,
    obstacles: &'a [Rect],
    radius: f32,
}

fn valid_rect(r: &Rect) -> bool {
    r.iter().all(|v| v.is_finite()) && r[0] < r[1] && r[2] < r[3]
}

impl<'a> FlatWorld<'a> {
    /// Validate finite bounds, obstacle extents and nonnegative footprint radius.
    pub fn new(bounds: Rect, obstacles: &'a [Rect], radius: f32) -> Result<Self, &'static str> {
        if !valid_rect(&bounds) || !radius.is_finite() || radius < 0.0 {
            return Err("invalid center bounds or radius");
        }
        for r in obstacles {
            if !valid_rect(r)
                || ![r[0] - radius, r[1] + radius, r[2] - radius, r[3] + radius]
                    .iter()
                    .all(|v| v.is_finite())
            {
                return Err("invalid or overflowing obstacle");
            }
        }
        Ok(Self {
            bounds,
            obstacles,
            radius,
        })
    }

    /// Move a finite center by a finite horizontal displacement; Y is preserved.
    /// Starting outside bounds or strictly inside an expanded obstacle is an
    /// error, not an automatic teleport or depenetration. Exact contact is valid.
    /// On error no position is returned; the caller keeps its old state.
    pub fn move_center(&self, pos: Vec3, delta: Vec3) -> Result<Vec3, &'static str> {
        if ![pos.x, pos.y, pos.z, delta.x, delta.y, delta.z]
            .iter()
            .all(|v| v.is_finite())
            || !(pos.x + delta.x).is_finite()
            || !(pos.z + delta.z).is_finite()
        {
            return Err("non-finite position or displacement");
        }
        if pos.x < self.bounds[0]
            || pos.x > self.bounds[1]
            || pos.z < self.bounds[2]
            || pos.z > self.bounds[3]
        {
            return Err("center outside bounds");
        }
        for b in self.obstacles {
            if pos.x > b[0] - self.radius
                && pos.x < b[1] + self.radius
                && pos.z > b[2] - self.radius
                && pos.z < b[3] + self.radius
            {
                return Err("center starts inside expanded obstacle");
            }
        }
        let x = self.sweep(pos.x, pos.z, delta.x, true);
        let z = self.sweep(pos.z, x, delta.z, false);
        Ok(Vec3::new(x, pos.y, z))
    }

    fn sweep(&self, start: f32, cross: f32, delta: f32, x_axis: bool) -> f32 {
        let (min, max) = if x_axis {
            (self.bounds[0], self.bounds[1])
        } else {
            (self.bounds[2], self.bounds[3])
        };
        let mut end = (start + delta).clamp(min, max);
        for b in self.obstacles {
            let (lo, hi, clo, chi) = if x_axis {
                (b[0], b[1], b[2], b[3])
            } else {
                (b[2], b[3], b[0], b[1])
            };
            if cross > clo - self.radius && cross < chi + self.radius {
                let (lo, hi) = (lo - self.radius, hi + self.radius);
                if delta > 0.0 && start <= lo && end > lo {
                    end = lo;
                }
                if delta < 0.0 && start >= hi && end < hi {
                    end = hi;
                }
            }
        }
        end
    }
}

/// Convert relative input to a horizontal displacement. Components are clamped
/// to [-1,1] and diagonals normalized. Caller chooses the dt limit policy.
pub fn walk_delta(
    yaw: f32,
    forward: f32,
    right: f32,
    speed: f32,
    dt: f32,
) -> Result<Vec3, &'static str> {
    if ![yaw, forward, right, speed, dt]
        .iter()
        .all(|v| v.is_finite())
        || speed < 0.0
        || dt < 0.0
        || !(speed * dt).is_finite()
    {
        return Err("invalid walk parameters");
    }
    let forward = forward.clamp(-1.0, 1.0);
    let right = right.clamp(-1.0, 1.0);
    let length = (forward * forward + right * right).sqrt().max(1.0);
    let f = crate::forward_dir(yaw, 0.0);
    let r = crate::right_dir(yaw);
    let motion = (f * forward + r * right) * (speed * dt / length);
    if ![motion.x, motion.y, motion.z].iter().all(|v| v.is_finite()) {
        return Err("walk displacement overflow");
    }
    Ok(motion)
}
