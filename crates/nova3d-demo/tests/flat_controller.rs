use nova3d::math::Vec3;
use nova3d_demo::flat_controller::{walk_delta, FlatWorld};
use proptest::prelude::*;

fn v(x: f32, z: f32) -> Vec3 {
    Vec3::new(x, 1.55, z)
}
fn close(a: f32, b: f32) {
    assert!((a - b).abs() < 0.0001, "{a} vs {b}");
}

#[test]
fn walk_normalizes_diagonal_rotates_with_yaw_and_preserves_partial_input() {
    let f = walk_delta(0., 1., 0., 2.4, 1.).unwrap();
    let d = walk_delta(0., 1., 1., 2.4, 1.).unwrap();
    close(f.length(), 2.4);
    close(d.length(), 2.4);
    close(walk_delta(0., 0.5, 0., 2.4, 1.).unwrap().length(), 1.2);
    let turn = walk_delta(std::f32::consts::PI, 1., 0., 2.4, 1.).unwrap();
    close(f.x + turn.x, 0.);
    close(f.z + turn.z, 0.);
    assert!(walk_delta(0., f32::NAN, 0., 1., 1.).is_err());
    assert!(walk_delta(0., 1., 0., -1., 1.).is_err());
    assert!(walk_delta(0., 1., 0., 1., -1.).is_err());
    assert!(walk_delta(0., 1., 0., f32::MAX, f32::MAX).is_err());
}

#[test]
fn swept_walls_and_obstacles_stop_both_directions_slide_and_keep_height() {
    let boxes = [[-1., 1., -1., 1.]];
    let w = FlatWorld::new([-5., 5., -5., 5.], &boxes, 0.25).unwrap();
    let a = w.move_center(v(-4., 0.), v(20., 0.)).unwrap();
    close(a.x, -1.25);
    close(a.z, 0.);
    close(a.y, 1.55);
    let b = w.move_center(v(4., 0.), v(-20., 0.)).unwrap();
    close(b.x, 1.25);
    let c = w.move_center(v(0., -4.), v(0., 20.)).unwrap();
    close(c.z, -1.25);
    let d = w.move_center(v(0., 4.), v(0., -20.)).unwrap();
    close(d.z, 1.25);
    let slide = w.move_center(v(-2., 0.), v(3., 0.8)).unwrap();
    close(slide.x, -1.25);
    close(slide.z, 0.8);
    let border = w.move_center(v(-4., 4.), v(50., 50.)).unwrap();
    close(border.x, 5.);
    close(border.z, 5.);
    let away = w.move_center(v(-1.25, 0.), v(-1., 0.)).unwrap();
    close(away.x, -2.25);
}

#[test]
fn closest_obstacle_wins_independent_of_input_order() {
    let a = [[0., 1., -1., 1.], [2., 3., -1., 1.]];
    let b = [a[1], a[0]];
    let w1 = FlatWorld::new([-10., 10., -5., 5.], &a, 0.25).unwrap();
    let w2 = FlatWorld::new([-10., 10., -5., 5.], &b, 0.25).unwrap();
    let p1 = w1.move_center(v(-3., 0.), v(8., 0.)).unwrap();
    let p2 = w2.move_center(v(-3., 0.), v(8., 0.)).unwrap();
    close(p1.x, -0.25);
    close(p1.x, p2.x);
}

#[test]
fn rejects_invalid_inputs_and_does_not_recover_from_initial_overlap() {
    let boxes = [[-1., 1., -1., 1.]];
    assert!(FlatWorld::new([0., 0., -1., 1.], &boxes, 0.25).is_err());
    assert!(FlatWorld::new([-5., 5., -5., 5.], &boxes, -1.).is_err());
    assert!(FlatWorld::new([-5., 5., -5., 5.], &[[0., f32::INFINITY, 0., 1.]], 0.).is_err());
    assert!(FlatWorld::new([-5., 5., -5., 5.], &[[0., f32::MAX, 0., 1.]], f32::MAX).is_err());
    let w = FlatWorld::new([-5., 5., -5., 5.], &boxes, 0.25).unwrap();
    assert!(w.move_center(v(0., 0.), v(0., 0.)).is_err());
    assert!(w.move_center(v(6., 0.), v(0., 0.)).is_err());
    assert!(w.move_center(v(-4., 0.), v(f32::NAN, 0.)).is_err());
    assert!(w
        .move_center(v(-4., 0.), Vec3::new(0., f32::INFINITY, 0.))
        .is_err());
    assert!(w.move_center(v(-1.25, 0.), v(0., 0.)).is_ok());
}

proptest! {
    #[test]
    fn repeated_steps_remain_outside_obstacle_and_within_bounds(
        moves in prop::collection::vec((-20f32..20., -20f32..20.), 1..100)
    ) {
        let boxes = [[-1.,1.,-1.,1.], [2.,3.,2.,3.]];
        let w = FlatWorld::new([-5.,5.,-5.,5.], &boxes, 0.25).unwrap();
        let mut p = v(-4., -4.);
        for (dx,dz) in moves {
            p = w.move_center(p, v(dx,dz)).unwrap();
            prop_assert!((-5. ..=5.).contains(&p.x) && (-5. ..=5.).contains(&p.z));
            for b in boxes { prop_assert!(!(p.x>b[0]-0.25 && p.x<b[1]+0.25 && p.z>b[2]-0.25 && p.z<b[3]+0.25)); }
        }
    }
}
