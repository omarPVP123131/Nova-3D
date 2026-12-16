//! Lightweight kinematic physics + character controller (roadmap M9-122/123).
//!
//! Self-contained: gravity, AABB-vs-AABB collision resolution against static
//! colliders and a ground plane, plus a walk/jump controller driven by `Input`.
//! No external physics dependency — deterministic and headless-testable.

use crate::gameplay::FpsController;
use crate::{Input, Time, Transform};
use nova3d::ecs::{Entity, World};
use nova3d_math::Vec3;

/// Linear velocity (m/s).
#[derive(Clone, Copy, Debug, Default)]
pub struct Velocity3D {
    pub linear: Vec3,
}

/// Axis-aligned box collider (half-extents), centered on the entity position.
#[derive(Clone, Copy, Debug)]
pub struct BoxCollider {
    pub half: Vec3,
}
impl Default for BoxCollider {
    fn default() -> Self {
        Self {
            half: Vec3::new(0.5, 0.5, 0.5),
        }
    }
}

/// A body affected by gravity and collision response.
#[derive(Clone, Copy, Debug)]
pub struct KinematicBody {
    pub grounded: bool,
    pub gravity_scale: f32,
}
impl Default for KinematicBody {
    fn default() -> Self {
        Self {
            grounded: false,
            gravity_scale: 1.0,
        }
    }
}

/// Walk/jump parameters. Pair with `FpsController` (for look yaw), `Velocity3D`,
/// `KinematicBody` and `BoxCollider` on the same entity.
#[derive(Clone, Copy, Debug)]
pub struct CharacterController {
    pub speed: f32,
    pub jump_speed: f32,
}
impl Default for CharacterController {
    fn default() -> Self {
        Self {
            speed: 5.0,
            jump_speed: 6.0,
        }
    }
}

/// Global physics constants.
#[derive(Clone, Copy, Debug)]
pub struct Physics {
    pub gravity: Vec3,
    pub ground_y: f32,
}
impl Default for Physics {
    fn default() -> Self {
        Self {
            gravity: Vec3::new(0.0, -9.81, 0.0),
            ground_y: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Aabb {
    min: Vec3,
    max: Vec3,
}
impl Aabb {
    fn center_half(center: Vec3, half: Vec3) -> Self {
        Self {
            min: center - half,
            max: center + half,
        }
    }
    fn overlaps(&self, o: Self) -> bool {
        self.min.x < o.max.x
            && self.max.x > o.min.x
            && self.min.y < o.max.y
            && self.max.y > o.min.y
            && self.min.z < o.max.z
            && self.max.z > o.min.z
    }
}

/// Apply gravity to kinematic bodies and integrate position from velocity.
pub fn physics_integrate(world: &mut World) {
    let (gravity_y, dt) = {
        let g = world
            .resource::<Physics>()
            .map(|p| p.gravity.y)
            .unwrap_or(-9.81);
        let dt = world
            .resource::<Time>()
            .map(|t| t.dt())
            .unwrap_or(1.0 / 60.0);
        (g, dt)
    };

    world.for_each2_mut::<KinematicBody, Velocity3D>(|_, body, vel| {
        vel.linear.y += gravity_y * body.gravity_scale * dt;
    });
    world.for_each2_mut::<Velocity3D, Transform>(|_, vel, tf| {
        tf.position += vel.linear * dt;
    });
}

/// Resolve kinematic bodies against static colliders and the ground plane.
pub fn physics_collide(world: &mut World) {
    let ground_y = world
        .resource::<Physics>()
        .map(|p| p.ground_y)
        .unwrap_or(0.0);

    // Static colliders (those without a KinematicBody).
    let statics: Vec<Aabb> = world
        .query2::<BoxCollider, Transform>()
        .filter(|(e, _, _)| !world.has::<KinematicBody>(*e))
        .map(|(_, c, t)| Aabb::center_half(t.position, c.half))
        .collect();

    let ids: Vec<Entity> = world
        .query2::<KinematicBody, BoxCollider>()
        .map(|(e, _, _)| e)
        .collect();

    for e in ids {
        let (half, mut pos, mut vel) = match (
            world.get::<BoxCollider>(e),
            world.get::<Transform>(e),
            world.get::<Velocity3D>(e),
        ) {
            (Some(c), Some(t), Some(v)) => (c.half, t.position, v.linear),
            _ => continue,
        };
        let mut grounded = false;

        // Ground plane.
        if pos.y - half.y < ground_y {
            pos.y = ground_y + half.y;
            if vel.y < 0.0 {
                vel.y = 0.0;
            }
            grounded = true;
        }

        // Static boxes: push out along the axis of least penetration.
        for s in &statics {
            let b = Aabb::center_half(pos, half);
            if !b.overlaps(*s) {
                continue;
            }
            let pen_x = (b.max.x - s.min.x).min(s.max.x - b.min.x);
            let pen_y = (b.max.y - s.min.y).min(s.max.y - b.min.y);
            let pen_z = (b.max.z - s.min.z).min(s.max.z - b.min.z);
            if pen_y <= pen_x && pen_y <= pen_z {
                let dir = if pos.y < (s.min.y + s.max.y) * 0.5 {
                    -1.0
                } else {
                    1.0
                };
                pos.y += dir * pen_y;
                if dir > 0.0 {
                    grounded = true;
                    if vel.y < 0.0 {
                        vel.y = 0.0;
                    }
                } else if vel.y > 0.0 {
                    vel.y = 0.0;
                }
            } else if pen_x <= pen_z {
                let dir = if pos.x < (s.min.x + s.max.x) * 0.5 {
                    -1.0
                } else {
                    1.0
                };
                pos.x += dir * pen_x;
                vel.x = 0.0;
            } else {
                let dir = if pos.z < (s.min.z + s.max.z) * 0.5 {
                    -1.0
                } else {
                    1.0
                };
                pos.z += dir * pen_z;
                vel.z = 0.0;
            }
        }

        if let Some(t) = world.get_mut::<Transform>(e) {
            t.position = pos;
        }
        if let Some(v) = world.get_mut::<Velocity3D>(e) {
            v.linear = vel;
        }
        if let Some(b) = world.get_mut::<KinematicBody>(e) {
            b.grounded = grounded;
        }
    }
}

/// Drive walk/jump from `Input` using the entity's `FpsController` yaw.
pub fn character_move_system(world: &mut World) {
    let input = match world.resource::<Input>() {
        Some(i) => *i,
        None => return,
    };

    let ids: Vec<Entity> = world
        .query::<CharacterController>()
        .map(|(e, _)| e)
        .collect();
    for e in ids {
        let (speed, jump_speed) = match world.get::<CharacterController>(e) {
            Some(c) => (c.speed, c.jump_speed),
            None => continue,
        };
        let yaw = world.get::<FpsController>(e).map(|c| c.yaw).unwrap_or(0.0);
        let grounded = world
            .get::<KinematicBody>(e)
            .map(|b| b.grounded)
            .unwrap_or(false);

        let fwd = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
        let right = Vec3::new(yaw.cos(), 0.0, -yaw.sin());
        let wish = fwd * (input.move_z * speed) + right * (input.move_x * speed);

        let mut vel = match world.get::<Velocity3D>(e) {
            Some(v) => v.linear,
            None => continue,
        };
        vel.x = wish.x;
        vel.z = wish.z;
        if input.move_y > 0.5 && grounded {
            vel.y = jump_speed;
        }
        if let Some(v) = world.get_mut::<Velocity3D>(e) {
            v.linear = vel;
        }
    }
}
