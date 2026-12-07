use timelineaudit::{class_exact, mid_p_one_sided, parse_claims, parse_date};

#[test]
fn mid_p_is_below_class_exact_and_matches_hand_value() {
    // capability 1 of 3 resolved hits, economy 2 of 2: total 5, hits 3, cn 3
    let t = "a\ts\tcapability\t2025-04-03\t2025-06-30\t-\t2025-06-30\thttps://example.org/x\n\
             b\ts\tcapability\t2025-04-03\t2025-06-30\t-\t-\thttps://example.org/x\n\
             c\ts\tcapability\t2025-04-03\t2025-06-30\t-\t-\thttps://example.org/x\n\
             d\ts\teconomy\t2025-04-03\t2025-06-30\t-\t2025-06-30\thttps://example.org/x\n\
             e\ts\teconomy\t2025-04-03\t2025-06-30\t-\t2025-06-30\thttps://example.org/x\n";
    let as_of = parse_date("2026-01-01").unwrap();
    let claims = parse_claims(t, as_of).unwrap();
    let ce = class_exact(&claims, as_of);
    let mid = mid_p_one_sided(&claims, as_of);
    assert_eq!((ce.capability_hits, ce.capability_n), (1, 3));
    // pmf(0)=0, pmf(1)=3/10: exact 0.3, mid 0.3-0.15=0.15
    assert!((ce.p_one_sided - 0.3).abs() < 1e-9);
    assert!((mid - 0.15).abs() < 1e-9);
}

#[test]
fn mid_p_is_nan_when_a_group_is_empty() {
    let t = "a\ts\tcapability\t2025-04-03\t2025-06-30\t-\t2025-06-30\thttps://example.org/x\n";
    let as_of = parse_date("2026-01-01").unwrap();
    let claims = parse_claims(t, as_of).unwrap();
    assert!(mid_p_one_sided(&claims, as_of).is_nan());
}
