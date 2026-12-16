//! AI tests: behavior trees (control flow + integration) and steering (M9-135/129).

use nova3d::ecs::World;
use nova3d::math::Vec3;
use nova3d_demo::ai::{
    action, arrive, flee, seek, BehaviorTree, BtStatus, Invert, Selector, Sequence,
};
use nova3d_demo::{
    physics_collide, physics_integrate, BoxCollider, KinematicBody, Physics, Time, Transform,
    Velocity3D,
};
use std::cell::Cell;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Default)]
struct Dummy;

fn ent() -> (World, nova3d::Entity) {
    let mut w = World::new();
    let e = w.spawn_one(Dummy);
    (w, e)
}

#[test]
fn sequence_succeeds_when_all_children_succeed() {
    let calls = Rc::new(Cell::new(0u32));
    let mut bt = BehaviorTree::new(Box::new(Sequence::new(vec![
        action({
            let c = calls.clone();
            move |_, _| {
                c.set(c.get() + 1);
                BtStatus::Success
            }
        }),
        action({
            let c = calls.clone();
            move |_, _| {
                if c.get() >= 1 {
                    BtStatus::Success
                } else {
                    BtStatus::Failure
                }
            }
        }),
    ])));
    let (mut w, e) = ent();
    assert_eq!(bt.tick(&mut w, e), BtStatus::Success);
    assert_eq!(calls.get(), 1);
}

#[test]
fn selector_falls_through_to_success() {
    let mut bt = BehaviorTree::new(Box::new(Selector::new(vec![
        action(|_, _| BtStatus::Failure),
        action(|_, _| BtStatus::Success),
        action(|_, _| BtStatus::Success),
    ])));
    let (mut w, e) = ent();
    assert_eq!(bt.tick(&mut w, e), BtStatus::Success);
}

#[test]
fn sequence_fails_on_first_failure() {
    let mut bt = BehaviorTree::new(Box::new(Sequence::new(vec![
        action(|_, _| BtStatus::Failure),
        action(|_, _| BtStatus::Success),
    ])));
    let (mut w, e) = ent();
    assert_eq!(bt.tick(&mut w, e), BtStatus::Failure);
}

#[test]
fn running_resumes_on_next_tick() {
    let state = Rc::new(Cell::new(0u32));
    let mut bt = BehaviorTree::new(Box::new(Sequence::new(vec![action({
        let s = state.clone();
        move |_, _| {
            s.set(s.get() + 1);
            if s.get() >= 3 {
                BtStatus::Success
            } else {
                BtStatus::Running
            }
        }
    })])));
    let (mut w, e) = ent();
    assert_eq!(bt.tick(&mut w, e), BtStatus::Running);
    assert_eq!(bt.tick(&mut w, e), BtStatus::Running);
    assert_eq!(bt.tick(&mut w, e), BtStatus::Success);
    assert_eq!(state.get(), 3);
}

#[test]
fn invert_decorator_flips_status() {
    let mut bt = BehaviorTree::new(Box::new(Invert(action(|_, _| BtStatus::Success))));
    let (mut w, e) = ent();
    assert_eq!(bt.tick(&mut w, e), BtStatus::Failure);
}

#[test]
fn steering_seek_points_at_target() {
    let v = seek(Vec3::ZERO, Vec3::new(10.0, 0.0, 0.0), 5.0);
    assert!((v - Vec3::new(5.0, 0.0, 0.0)).length() < 1e-4);
    assert!(seek(Vec3::ZERO, Vec3::ZERO, 5.0) == Vec3::ZERO);
}

#[test]
fn steering_arrive_slows_near_target() {
    let far = arrive(Vec3::ZERO, Vec3::new(10.0, 0.0, 0.0), 5.0, 2.0);
    let near = arrive(
        Vec3::new(9.5, 0.0, 0.0),
        Vec3::new(10.0, 0.0, 0.0),
        5.0,
        2.0,
    );
    assert!(far.length() > near.length(), "must slow down when close");
}

#[test]
fn steering_flee_runs_away() {
    let v = flee(Vec3::ZERO, Vec3::new(1.0, 0.0, 0.0), 3.0);
    assert!(v.x < 0.0, "flee must point away from threat");
}

#[test]
fn behavior_drives_entity_via_physics() {
    let mut w = World::new();
    w.insert_resource(Time::default());
    w.insert_resource(Physics::default());
    let target = Vec3::new(8.0, 0.0, 0.0);
    let e = w.spawn((
        Transform::at(Vec3::new(0.0, 0.5, 0.0)),
        Velocity3D::default(),
        KinematicBody {
            grounded: true,
            gravity_scale: 0.0,
        },
        BoxCollider {
            half: Vec3::new(0.5, 0.5, 0.5),
        },
    ));

    let mut bt = BehaviorTree::new(action(move |world, ent| {
        let pos = world.get::<Transform>(ent).unwrap().position;
        world.get_mut::<Velocity3D>(ent).unwrap().linear = seek(pos, target, 4.0);
        BtStatus::Running
    }));

    for _ in 0..60 {
        bt.tick(&mut w, e);
        physics_integrate(&mut w);
        physics_collide(&mut w);
    }
    let pos = w.get::<Transform>(e).unwrap().position;
    assert!(pos.x > 1.0, "entity must move toward target: x={}", pos.x);
}
