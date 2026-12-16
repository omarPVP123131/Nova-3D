//! RTS selection + command tests (G3).

use nova3d::ecs::World;
use nova3d::math::Vec3;
use nova3d_demo::{
    astar, clear_selection, command_move, path_follow_system, physics_collide, physics_integrate,
    select_in_box, selection_count, BoxCollider, Grid, KinematicBody, Navigation, PathFollower,
    Physics, Selectable, Selected, Time, Transform, Velocity3D,
};

fn nav() -> Navigation {
    Navigation {
        grid: Grid::new(12, 12),
        origin: Vec3::ZERO,
        cell_size: 1.0,
        y: 0.9,
    }
}

fn unit(world: &mut World, pos: Vec3) {
    world.spawn((
        Selectable,
        KinematicBody::default(),
        BoxCollider {
            half: Vec3::new(0.3, 0.9, 0.3),
        },
        Velocity3D::default(),
        Transform::at(pos),
    ));
}

#[test]
fn box_selects_only_units_inside() {
    let mut w = World::new();
    w.insert_resource(Time::default());
    w.insert_resource(Physics::default());
    w.insert_resource(nav());
    unit(&mut w, Vec3::new(0.0, 0.9, 0.0));
    unit(&mut w, Vec3::new(5.0, 0.9, 0.0));
    unit(&mut w, Vec3::new(10.0, 0.9, 0.0));

    select_in_box(&mut w, Vec3::new(2.0, 0.0, -1.0), Vec3::new(6.0, 0.0, 1.0));
    assert_eq!(selection_count(&w), 1, "only the middle unit is in the box");

    // The selected entity actually carries the Selected component.
    assert_eq!(w.query::<Selected>().count(), 1);
}

#[test]
fn clear_selection_deselects_all() {
    let mut w = World::new();
    w.insert_resource(Time::default());
    w.insert_resource(Physics::default());
    w.insert_resource(nav());
    unit(&mut w, Vec3::new(0.0, 0.9, 0.0));
    unit(&mut w, Vec3::new(2.0, 0.9, 0.0));
    select_in_box(&mut w, Vec3::new(-5.0, 0.0, -5.0), Vec3::new(5.0, 0.0, 5.0));
    assert_eq!(selection_count(&w), 2);
    clear_selection(&mut w);
    assert_eq!(selection_count(&w), 0);
}

#[test]
fn command_move_routes_selected_unit_to_target() {
    let mut w = World::new();
    w.insert_resource(Time::default());
    w.insert_resource(Physics::default());
    w.insert_resource(nav());
    unit(&mut w, Vec3::new(0.0, 0.9, 0.0));

    select_in_box(&mut w, Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 0.0, 1.0));
    command_move(&mut w, Vec3::new(5.0, 0.9, 0.0), 4.0);

    // A path must have been assigned.
    assert_eq!(w.query::<PathFollower>().count(), 1);

    for _ in 0..800 {
        path_follow_system(&mut w);
        physics_integrate(&mut w);
        physics_collide(&mut w);
    }
    let pos = w
        .query2::<PathFollower, Transform>()
        .next()
        .unwrap()
        .2
        .position;
    let arrived = w.query::<PathFollower>().next().unwrap().1.arrived;
    assert!(
        (pos.x - 5.0).abs() < 0.3,
        "unit must reach target: x={}",
        pos.x
    );
    assert!(arrived);
}

#[test]
fn command_move_skips_unreachable_target() {
    let mut w = World::new();
    let mut n = nav();
    // Wall the goal cell (5,0) in on all sides.
    for &(dx, dy) in &[
        (1, 0),
        (-1, 0),
        (0, 1),
        (0, -1),
        (1, 1),
        (1, -1),
        (-1, 1),
        (-1, -1),
    ] {
        n.grid.set_blocked(5 + dx, dy, true);
    }
    w.insert_resource(Time::default());
    w.insert_resource(Physics::default());
    w.insert_resource(n);
    unit(&mut w, Vec3::new(0.0, 0.9, 0.0));

    select_in_box(&mut w, Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 0.0, 1.0));
    // Pre-assign a follower so we can prove it gets cleared on unreachable order.
    let e = w.query::<Selected>().next().unwrap().0;
    w.insert(e, PathFollower::new(vec![Vec3::new(9.0, 0.9, 9.0)], 4.0));

    command_move(&mut w, Vec3::new(5.0, 0.9, 0.0), 4.0);
    assert_eq!(
        w.query::<PathFollower>().count(),
        0,
        "no path for unreachable target"
    );
}

#[test]
fn astar_confirm_grid_reachable_in_test_nav() {
    let n = nav();
    assert!(astar(&n.grid, (0, 0), (5, 0)).is_some());
}
