use timelineaudit::slip_gap_power;

#[test]
fn deterministic_and_rates_in_unit_interval() {
    let a = slip_gap_power(7, &[10], 20, 100, 3.0);
    assert_eq!(a, slip_gap_power(7, &[10], 20, 100, 3.0));
    assert!((0.0..=1.0).contains(&a[0].power));
    assert!((0.0..=1.0).contains(&a[0].null_exclusion));
}

#[test]
fn large_gap_is_detected() {
    let r = slip_gap_power(7, &[40], 40, 200, 20.0);
    assert!(r[0].power > 0.95);
}
