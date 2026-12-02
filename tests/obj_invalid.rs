use nova3d::obj;

#[test]
fn invalid_position_indices_return_error_instead_of_panicking() {
    for index in ["0", "2", "-2", "-2147483648"] {
        let text = format!("v 0 0 0\nf {index} 1 1\n");
        assert!(obj::parse(&text).is_err(), "index {index} must be rejected");
    }
}

#[test]
fn valid_negative_position_indices_work() {
    let mesh = obj::parse("v 0 0 0\nv 1 0 0\nv 0 1 0\nf -3 -2 -1\n").unwrap();
    assert_eq!(mesh.triangle_count(), 1);
}
