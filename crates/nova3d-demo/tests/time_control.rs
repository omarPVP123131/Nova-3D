//! Time control tests (G5): pause freezes the sim, time-scale speeds it up.

use nova3d::ecs::World;
use nova3d::math::Vec3;
use nova3d_demo::{
    physics_collide, physics_integrate, BoxCollider, KinematicBody, Physics, Time, Transform,
    Velocity3D,
};

fn falling_world(time: Time) -> World {
    let mut w = World::new();
    w.insert_resource(time);
    w.insert_resource(Physics::default());
    w.spawn((
        KinematicBody::default(),
        BoxCollider {
            half: Vec3::new(0.4, 0.9, 0.4),
        },
        Velocity3D::default(),
        Transform::at(Vec3::new(0.0, 5.0, 0.0)),
    ));
    w
}

fn step(w: &mut World) {
    physics_integrate(w);
    physics_collide(w);
}

fn y_of(w: &World) -> f32 {
    w.query2::<KinematicBody, Transform>()
        .next()
        .unwrap()
        .2
        .position
        .y
}

#[test]
fn pause_freezes_the_simulation() {
    let t = Time {
        paused: true,
        ..Time::default()
    };
    let mut w = falling_world(t);
    let before = y_of(&w);
    for _ in 0..60 {
        step(&mut w);
    }
    assert!(
        (y_of(&w) - before).abs() < 1e-4,
        "paused world must not move"
    );
}

#[test]
fn time_scale_doubles_motion() {
    let mut normal = falling_world(Time::default());
    let mut fast = {
        let t = Time {
            scale: 2.0,
            ..Time::default()
        };
        falling_world(t)
    };
    for _ in 0..30 {
        step(&mut normal);
        step(&mut fast);
    }
    assert!(y_of(&fast) < y_of(&normal), "2x scale must fall further");
}
