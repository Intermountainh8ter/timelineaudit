use timelineaudit::{clopper_pearson, hit_interval, parse_claims, parse_date};

#[test]
fn five_of_ten_matches_published_interval() {
    let (lo, hi) = clopper_pearson(5, 10, 0.95);
    assert!((lo - 0.187086).abs() < 1e-4);
    assert!((hi - 0.812914).abs() < 1e-4);
}

#[test]
fn edges_are_closed() {
    assert_eq!(clopper_pearson(0, 4, 0.95).0, 0.0);
    assert_eq!(clopper_pearson(4, 4, 0.95).1, 1.0);
    assert!((clopper_pearson(0, 4, 0.95).1 - 0.60236).abs() < 1e-4);
    assert!(clopper_pearson(0, 0, 0.95).0.is_nan());
}

#[test]
fn counts_resolved_only() {
    let t = "a\ts\tcapability\t2025-04-03\t2025-06-30\t-\t2025-06-30\thttps://example.org/x\n\
             b\ts\teconomy\t2025-04-03\t2025-06-30\t-\t-\thttps://example.org/x\n";
    let as_of = parse_date("2026-01-01").unwrap();
    let claims = parse_claims(t, as_of).unwrap();
    let r = hit_interval(&claims, as_of);
    assert_eq!(
        (r.hits, r.n, r.capability_hits, r.capability_n),
        (1, 2, 1, 1)
    );
}
