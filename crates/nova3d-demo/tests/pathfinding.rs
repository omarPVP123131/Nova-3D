//! Pathfinding (A*) tests (M9-128): correctness, obstacles, no-path,
//! determinism, ASCII output, and ECS path-following.

use nova3d::ecs::World;
use nova3d::math::Vec3;
use nova3d_demo::{
    astar, grid_to_ascii, path_follow_system, physics_collide, physics_integrate, BoxCollider,
    Grid, KinematicBody, PathFollower, Physics, Time, Transform, Velocity3D,
};

#[test]
fn open_grid_diagonal_path_is_optimal() {
    let g = Grid::new(5, 5);
    let path = astar(&g, (0, 0), (4, 4)).expect("path exists on open grid");
    assert_eq!(path.first(), Some(&(0, 0)));
    assert_eq!(path.last(), Some(&(4, 4)));
    // 4 diagonal steps => 5 points.
    assert_eq!(path.len(), 5);
}

#[test]
fn obstacles_force_a_detour() {
    let mut g = Grid::new(5, 5);
    // Wall across the middle, leaving a 1-cell gap at the edge.
    for x in 0..4 {
        g.set_blocked(x, 2, true);
    }
    let path = astar(&g, (0, 0), (0, 4)).expect("path exists around wall");
    // Must not pass through any blocked cell.
    for &(x, y) in &path {
        assert!(!g.blocked(x, y), "path enters a blocked cell");
    }
    // Longer than the unconstrained diagonal.
    assert!(path.len() > 5);
}

#[test]
fn no_path_when_goal_sealed() {
    let mut g = Grid::new(5, 5);
    // Seal the goal at (2,2) on all four sides.
    for &(dx, dy) in &[(1, 0), (-1, 0), (0, 1), (0, -1)] {
        g.set_blocked(2 + dx, 2 + dy, true);
    }
    assert!(astar(&g, (0, 0), (2, 2)).is_none());
}

#[test]
fn blocked_start_or_goal_yields_none() {
    let mut g = Grid::new(3, 3);
    g.set_blocked(0, 0, true);
    assert!(astar(&g, (0, 0), (2, 2)).is_none());
}

#[test]
fn astar_is_deterministic() {
    let mut g = Grid::new(8, 8);
    g.set_blocked(3, 3, true);
    g.set_blocked(4, 4, true);
    let a = astar(&g, (0, 0), (7, 7));
    let b = astar(&g, (0, 0), (7, 7));
    assert_eq!(a, b);
}

#[test]
fn ascii_marks_start_goal_and_path() {
    let g = Grid::new(5, 5);
    let path = astar(&g, (0, 0), (4, 4)).unwrap();
    let s = grid_to_ascii(&g, &path);
    assert!(s.contains('S'), "missing start marker");
    assert!(s.contains('G'), "missing goal marker");
    assert!(s.contains('*'), "missing path marker");
}

#[test]
fn ecs_agent_follows_waypoints_and_arrives() {
    let mut w = World::new();
    w.insert_resource(Time::default());
    w.insert_resource(Physics::default());
    // Agent at x=0 on the ground.
    w.spawn((
        KinematicBody::default(),
        BoxCollider {
            half: Vec3::new(0.4, 0.9, 0.4),
        },
        Velocity3D::default(),
        PathFollower::new(vec![Vec3::new(5.0, 0.9, 0.0)], 4.0),
        Transform::at(Vec3::new(0.0, 0.9, 0.0)),
    ));

    for _ in 0..600 {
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
        (pos.x - 5.0).abs() < 0.2,
        "agent must reach goal, x={}",
        pos.x
    );
    assert!(arrived, "agent must mark arrived");
}
