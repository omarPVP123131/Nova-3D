//! CPU particle system (roadmap M9-127). Particles are entities with a
//! `Particle` component + `Transform`; they integrate, age, and despawn.

use crate::{Time, Transform};
use nova3d::ecs::{Entity, World};
use nova3d_math::Vec3;

const GRAVITY: f32 = -9.81;

/// A single particle: velocity, lifetime and a gravity multiplier.
#[derive(Clone, Copy, Debug)]
pub struct Particle {
    pub velocity: Vec3,
    pub life: f32,
    pub max_life: f32,
    pub gravity: f32,
}

impl Particle {
    pub fn new(velocity: Vec3, life: f32) -> Self {
        Self {
            velocity,
            life,
            max_life: life,
            gravity: 1.0,
        }
    }
}

/// Emit `count` particles at `pos` with the given `velocity` and `life`.
pub fn emit(world: &mut World, pos: Vec3, count: usize, velocity: Vec3, life: f32) {
    for _ in 0..count {
        world.spawn((Particle::new(velocity, life), Transform::at(pos)));
    }
}

/// Integrate particles (gravity + motion) and despawn expired ones.
pub fn particle_system(world: &mut World) {
    let dt = world
        .resource::<Time>()
        .map(|t| t.dt())
        .unwrap_or(1.0 / 60.0);

    world.for_each2_mut::<Particle, Transform>(|_, p, t| {
        p.velocity.y += GRAVITY * p.gravity * dt;
        t.position += p.velocity * dt;
        p.life -= dt;
    });

    // Despawn expired particles.
    let dead: Vec<Entity> = world
        .query::<Particle>()
        .filter(|(_, p)| p.life <= 0.0)
        .map(|(e, _)| e)
        .collect();
    for e in dead {
        world.despawn(e);
    }
}
