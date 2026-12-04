//! Mathematical invariants for the standalone hypothesis, not proof of GPU parity.
#[path = "../examples/cobertura_experimental/mod.rs"]
mod model;
use model::Triangle;
#[test]
fn shared_edge_has_one_owner_in_both_windings_and_modes() {
    let points = [(8.5, 8.5), (54.5, 12.5), (50.5, 50.5), (12.5, 54.5)];
    for q in [false, true] {
        for rev in [false, true] {
            let ids = if rev {
                [[0, 2, 1], [0, 3, 2]]
            } else {
                [[0, 1, 2], [0, 2, 3]]
            };
            let a = Triangle::new(ids[0].map(|i| points[i]), [0.5; 3], 0, 0, q).unwrap();
            let b = Triangle::new(ids[1].map(|i| points[i]), [0.5; 3], 0, 1, q).unwrap();
            for i in 9..50 {
                assert_eq!(
                    usize::from(a.sample(i, i).is_some()) + usize::from(b.sample(i, i).is_some()),
                    1,
                    "diagonal {i}, rev={rev} quant={q}"
                );
            }
        }
    }
}
#[test]
fn quantization_may_collapse_tiny_triangles_without_panicking() {
    let p = [(1., 1.), (1.001, 1.), (1., 1.001)];
    assert!(Triangle::new(p, [0.5; 3], 0, 0, false).is_some());
    assert!(Triangle::new(p, [0.5; 3], 0, 0, true).is_none());
}
#[test]
fn nearer_plane_wins_only_inside_its_mask() {
    let p = [(3., 3.), (50., 3.), (3., 50.)];
    let a = Triangle::new(p, [0.2; 3], 0, 0, true).unwrap();
    let b = Triangle::new(p, [0.8; 3], 1, 0, true).unwrap();
    assert_eq!(model::winner(&[b, a], 4, 4).map(|x| x.0), Some(0));
    assert_eq!(model::winner(&[a, b], 60, 60), None);
}
