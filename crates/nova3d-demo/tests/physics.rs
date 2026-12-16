//! Physics + character controller tests (M9-122/123).

use nova3d::ecs::World;
use nova3d::math::Vec3;
use nova3d_demo::{
    character_move_system, physics_collide, physics_integrate, BoxCollider, CharacterController,
    FpsController, Input, KinematicBody, Physics, Time, Transform, Velocity3D,
};

/// World with the resources the physics systems read (Time, Physics, Input).
fn setup() -> World {
    let mut w = World::new();
    w.insert_resource(Time::default());
    w.insert_resource(Physics::default());
    w.insert_resource(Input::default());
    w
}

/// A player entity: kinematic body + collider + velocity + controller + yaw.
fn spawn_player(world: &mut World, pos: Vec3) {
    world.spawn((
        KinematicBody::default(),
        BoxCollider {
            half: Vec3::new(0.4, 0.9, 0.4),
        },
        Velocity3D::default(),
        CharacterController::default(),
        FpsController::default(),
        Transform::at(pos),
    ));
}

fn step(world: &mut World) {
    character_move_system(world);
    physics_integrate(world);
    physics_collide(world);
}

fn player_pos(world: &World) -> Vec3 {
    world
        .query2::<KinematicBody, Transform>()
        .next()
        .unwrap()
        .2
        .position
}

fn player_grounded(world: &World) -> bool {
    world.query::<KinematicBody>().next().unwrap().1.grounded
}

fn set_input(world: &mut World, f: impl FnOnce(&mut Input)) {
    let mut inp = *world.resource::<Input>().unwrap();
    f(&mut inp);
    *world.resource_mut::<Input>().unwrap() = inp;
}

#[test]
fn gravity_falls_then_rests_on_ground() {
    let mut w = setup();
    spawn_player(&mut w, Vec3::new(0.0, 5.0, 0.0));

    let start_y = player_pos(&w).y;
    for _ in 0..300 {
        step(&mut w);
    }
    let end_y = player_pos(&w).y;
    assert!(end_y < start_y, "must fall: {start_y} -> {end_y}");
    assert!((end_y - 0.9).abs() < 1e-3, "must rest on ground: {end_y}");
    assert!(player_grounded(&w), "must be grounded at rest");
}

#[test]
fn body_does_not_fall_through_ground() {
    let mut w = setup();
    spawn_player(&mut w, Vec3::new(0.0, 0.9, 0.0));
    for _ in 0..120 {
        step(&mut w);
    }
    let y = player_pos(&w).y;
    assert!(y >= 0.9 - 1e-3, "must not sink below ground: {y}");
    assert!(player_grounded(&w));
}

#[test]
fn horizontal_input_moves_player() {
    let mut w = setup();
    spawn_player(&mut w, Vec3::new(0.0, 0.9, 0.0));
    set_input(&mut w, |i| i.move_z = 1.0); // forward (yaw 0 -> -Z)

    for _ in 0..10 {
        step(&mut w);
    }
    let z0 = player_pos(&w).z;
    for _ in 0..60 {
        step(&mut w);
    }
    let z1 = player_pos(&w).z;
    assert!(z1 < z0 - 1.0, "must walk forward (-Z): {z0} -> {z1}");
    assert!(player_grounded(&w), "stays grounded while walking");
}

#[test]
fn static_box_blocks_movement() {
    let mut w = setup();
    // A wall blocking -Z at z = -3 (front face z=-2.5).
    w.spawn((
        BoxCollider {
            half: Vec3::new(2.0, 0.5, 0.5),
        },
        Transform::at(Vec3::new(0.0, 0.5, -3.0)),
    ));
    spawn_player(&mut w, Vec3::new(0.0, 0.9, 0.0));
    set_input(&mut w, |i| i.move_z = 1.0);

    for _ in 0..210 {
        step(&mut w);
    }
    let z = player_pos(&w).z;
    // Player half-depth 0.4 + wall front face -2.5 -> center stops around -2.1.
    assert!(z > -2.5, "player must be blocked by the wall: z={z}");
}

#[test]
fn jump_raises_player_then_falls_back() {
    let mut w = setup();
    spawn_player(&mut w, Vec3::new(0.0, 0.9, 0.0));
    for _ in 0..10 {
        step(&mut w);
    } // settle & ground

    set_input(&mut w, |i| i.move_y = 1.0); // jump
    step(&mut w); // impulse applied
    set_input(&mut w, |i| i.move_y = 0.0); // release jump
    let peak_y = {
        let mut y = player_pos(&w).y;
        for _ in 0..60 {
            step(&mut w);
            y = y.max(player_pos(&w).y);
        }
        y
    };
    assert!(peak_y > 1.5, "must jump up: peak {peak_y}");

    for _ in 0..200 {
        step(&mut w);
    }
    assert!(player_grounded(&w), "must land");
    assert!(
        (player_pos(&w).y - 0.9).abs() < 1e-2,
        "must return to ground"
    );
}

#[test]
fn physics_is_deterministic() {
    fn run() -> Vec3 {
        let mut w = setup();
        spawn_player(&mut w, Vec3::new(0.0, 4.0, 0.0));
        set_input(&mut w, |i| i.move_z = 0.5);
        for _ in 0..120 {
            step(&mut w);
        }
        player_pos(&w)
    }
    assert_eq!(run(), run());
}
