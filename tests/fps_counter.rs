use nova3d::diagnostics::FrameRateStats;

#[test]
fn fps_uses_total_time_not_arithmetic_mean_of_instantaneous_rates() {
    let s = FrameRateStats::from_frame_times_ms(&[10.0, 20.0, 40.0]).unwrap();
    assert_eq!(s.frames, 3);
    assert!((s.avg_fps - 3000.0 / 70.0).abs() < 1e-12);
    assert!((s.min_fps - 25.0).abs() < 1e-12);
    assert!((s.max_fps - 100.0).abs() < 1e-12);
}

#[test]
fn fps_rejects_zero_invalid_and_empty_samples() {
    for values in [
        &[][..],
        &[0.0][..],
        &[-1.0][..],
        &[f64::NAN][..],
        &[f64::INFINITY][..],
        &[10.0, 0.0][..],
    ] {
        assert!(FrameRateStats::from_frame_times_ms(values).is_none());
    }
}
