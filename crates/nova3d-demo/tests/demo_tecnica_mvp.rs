#[path = "../examples/demo_tecnica_shared/mod.rs"]
#[allow(dead_code)]
mod demo;
use demo::{Controls, Demo};
use nova3d::math::Vec3;
fn move_for(s: &mut Demo, c: Controls, steps: usize, dt: f32) {
    for _ in 0..steps {
        s.step(c, dt);
    }
}
#[test]
fn movement_is_time_based_and_diagonal_normalized() {
    let f = Controls {
        forward: 1.,
        ..Controls::default()
    };
    let mut a = Demo::default();
    let mut b = a.clone();
    move_for(&mut a, f, 30, 1. / 30.);
    move_for(&mut b, f, 120, 1. / 120.);
    assert!((a.pos.z - b.pos.z).abs() < 0.0001);
    assert!((a.pos.z - 0.6).abs() < 0.0001);
    let mut d = Demo::default();
    move_for(
        &mut d,
        Controls {
            forward: 1.,
            right: 1.,
            ..Controls::default()
        },
        60,
        1. / 60.,
    );
    let dist = ((d.pos.x).powi(2) + (3. - d.pos.z).powi(2)).sqrt();
    assert!((dist - 2.4).abs() < 0.001);
}
#[test]
fn walls_and_crates_stop_swept_motion_and_allow_sliding() {
    let mut a = Demo::default();
    move_for(
        &mut a,
        Controls {
            forward: 1.,
            ..Controls::default()
        },
        200,
        0.1,
    );
    assert!((a.pos.z + 3.72).abs() < 0.0001);
    let mut b = Demo::default();
    b.pos = Vec3::new(0., 1.55, 0.);
    move_for(
        &mut b,
        Controls {
            right: -1.,
            ..Controls::default()
        },
        40,
        0.1,
    );
    assert!((b.pos.x + 0.77).abs() < 0.0001);
    move_for(
        &mut b,
        Controls {
            forward: 1.,
            ..Controls::default()
        },
        20,
        0.1,
    );
    assert!(b.pos.z < -1.);
    move_for(
        &mut b,
        Controls {
            right: -1.,
            ..Controls::default()
        },
        40,
        0.1,
    );
    assert!((b.pos.x + 2.72).abs() < 0.0001);
}
#[test]
fn interaction_requires_proximity_and_facing_and_toggles_once_per_press() {
    let mut s = Demo::default();
    let e = Controls {
        interact: true,
        ..Controls::default()
    };
    assert!(!s.step(e, 0.));
    assert!(!s.enabled);
    s.pos.z = -2.2;
    s.yaw = std::f32::consts::PI;
    assert!(!s.step(e, 0.));
    assert!(!s.enabled);
    s.yaw = 0.;
    assert!(s.step(e, 0.));
    assert!(s.enabled);
    assert!(s.step(e, 0.));
    assert!(!s.enabled);
}
#[test]
fn huge_or_invalid_delta_does_not_teleport_player() {
    let mut s = Demo::default();
    let f = Controls {
        forward: 1.,
        ..Controls::default()
    };
    s.step(f, f32::NAN);
    assert_eq!(s.pos.z, 3.);
    s.step(f, 100.);
    assert!((s.pos.z - 2.76).abs() < 0.0001);
}
