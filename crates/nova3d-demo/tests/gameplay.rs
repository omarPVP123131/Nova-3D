//! Gameplay controller tests: FPS movement direction, look, and determinism.

use nova3d::ecs::World;
use nova3d::math::Vec3;
use nova3d_demo::{
    forward_dir, fps_camera_system, fps_move_system, right_dir, ActiveCamera, CameraSettings,
    FpsController, Input, Time, Transform,
};

fn world_with_player() -> World {
    let mut w = World::new();
    w.insert_resource(Time::default());
    w.insert_resource(Input::default());
    w.insert_resource(CameraSettings::default());
    w.insert_resource(ActiveCamera(nova3d::Camera::new(
        Vec3::ZERO,
        Vec3::new(0.0, 0.0, -1.0),
        0.8,
        4.0 / 3.0,
    )));
    w.spawn((FpsController::default(), Transform::at(Vec3::ZERO)));
    w
}

fn run(world: &mut World, steps: usize) {
    for _ in 0..steps {
        fps_move_system(world);
    }
}

#[test]
fn forward_input_moves_toward_minus_z() {
    let mut w = world_with_player();
    // Hold forward for 60 ticks.
    {
        let mut inp = *w.resource::<Input>().unwrap();
        inp.move_z = 1.0;
        *w.resource_mut::<Input>().unwrap() = inp;
    }
    run(&mut w, 60);

    let (_, _, tf) = w.query2::<FpsController, Transform>().next().unwrap();
    assert!(
        tf.position.z < -1.0,
        "forward must decrease z, got {:?}",
        tf.position
    );
    assert!(tf.position.x.abs() < 1e-3, "no strafe drift");
    assert!(tf.position.y.abs() < 1e-3, "no vertical drift");
}

#[test]
fn strafe_input_moves_along_x() {
    let mut w = world_with_player();
    {
        let mut inp = *w.resource::<Input>().unwrap();
        inp.move_x = 1.0;
        *w.resource_mut::<Input>().unwrap() = inp;
    }
    run(&mut w, 60);
    let (_, _, tf) = w.query2::<FpsController, Transform>().next().unwrap();
    assert!(tf.position.x > 1.0, "strafe right must increase x");
}

#[test]
fn look_changes_camera_target() {
    let mut w = world_with_player();
    {
        let mut inp = *w.resource::<Input>().unwrap();
        inp.look_delta = (200.0, 0.0); // turn
        *w.resource_mut::<Input>().unwrap() = inp;
    }
    fps_move_system(&mut w);
    fps_camera_system(&mut w);

    let target = w.resource::<ActiveCamera>().unwrap().0.target;
    // After turning, the look direction is no longer straight -Z.
    let dir = target - Vec3::ZERO;
    assert!(
        dir.x.abs() > 1e-3 || dir.z > -1.0 + 1e-3,
        "camera should have turned"
    );
}

#[test]
fn pitch_is_clamped() {
    let mut w = world_with_player();
    {
        let mut inp = *w.resource::<Input>().unwrap();
        inp.look_delta = (0.0, 1_000_000.0); // absurd upward look
        *w.resource_mut::<Input>().unwrap() = inp;
    }
    fps_move_system(&mut w);
    let (_, c, _) = w.query2::<FpsController, Transform>().next().unwrap();
    assert!(
        c.pitch <= 1.55 + 1e-3,
        "pitch must be clamped, got {}",
        c.pitch
    );
}

#[test]
fn controller_is_deterministic() {
    fn simulate() -> Vec3 {
        let mut w = world_with_player();
        {
            let mut inp = *w.resource::<Input>().unwrap();
            inp.move_z = 1.0;
            inp.move_x = -0.5;
            inp.look_delta = (7.0, 3.0);
            *w.resource_mut::<Input>().unwrap() = inp;
        }
        run(&mut w, 100);
        let (_, _, tf) = w.query2::<FpsController, Transform>().next().unwrap();
        tf.position
    }
    assert_eq!(simulate(), simulate());
}

#[test]
fn forward_and_right_are_orthonormal_at_rest() {
    let f = forward_dir(0.0, 0.0);
    let r = right_dir(0.0);
    assert!((f.length() - 1.0).abs() < 1e-5);
    assert!((r.length() - 1.0).abs() < 1e-5);
    assert!(f.dot(r).abs() < 1e-5, "forward/right must be perpendicular");
}
