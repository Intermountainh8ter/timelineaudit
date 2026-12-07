use timelineaudit::{agresti_coull, agresti_coull_interval, parse_claims, parse_date};

#[test]
fn agresti_coull_known_values() {
    let (l, u) = agresti_coull(5, 10);
    assert!((u - l - 0.526814).abs() < 1e-5);
    let (l, u) = agresti_coull(1, 4);
    assert!((u - l - 0.676773).abs() < 1e-5);
    assert_eq!(agresti_coull(0, 0), (0.0, 1.0));
    let (l0, _) = agresti_coull(0, 4);
    assert_eq!(l0, 0.0);
}

#[test]
fn counts_resolved_only() {
    let t = "a\ts\tcapability\t2025-04-03\t2025-06-30\t-\t2025-06-30\thttps://example.org/x\n\
             b\ts\teconomy\t2025-01-03\t2025-12-30\t-\t-\thttps://example.org/x\n\
             c\ts\teconomy\t2025-04-03\t2025-06-30\t-\t-\thttps://example.org/x\n";
    let as_of = parse_date("2026-01-01").unwrap();
    let claims = parse_claims(t, as_of).unwrap();
    let r = agresti_coull_interval(&claims, as_of);
    assert_eq!(
        (r.hits, r.n, r.capability_hits, r.capability_n),
        (1, 3, 1, 1)
    );
    assert!(r.lower < r.upper);
}
