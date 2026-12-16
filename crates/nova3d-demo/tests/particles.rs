//! Particle system tests (M9-127).

use nova3d::ecs::World;
use nova3d::math::Vec3;
use nova3d_demo::{emit, particle_system, Particle, Time, Transform};

#[test]
fn particles_emit_move_and_die() {
    let mut w = World::new();
    w.insert_resource(Time::default());
    emit(&mut w, Vec3::ZERO, 5, Vec3::new(0.0, 5.0, 0.0), 0.5);
    assert_eq!(w.query::<Particle>().count(), 5);

    // After a step, particles have moved.
    particle_system(&mut w);
    let moved = w
        .query2::<Particle, Transform>()
        .any(|(_, _, t)| t.position.y.abs() > 0.0);
    assert!(moved, "particles must move after integration");

    // Age past lifetime -> all despawned.
    for _ in 0..60 {
        particle_system(&mut w);
    }
    assert_eq!(w.query::<Particle>().count(), 0);
}
