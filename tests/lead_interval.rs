use timelineaudit::{lead_interval, parse_claims, parse_date};

#[test]
fn splits_by_lead_and_counts_resolved_only() {
    let t = "a\ts\tcapability\t2025-04-03\t2025-06-30\t-\t2025-06-30\thttps://example.org/x\n\
             b\ts\teconomy\t2025-01-03\t2025-12-30\t-\t-\thttps://example.org/x\n\
             c\ts\teconomy\t2025-04-03\t2025-06-30\t-\t-\thttps://example.org/x\n";
    let as_of = parse_date("2026-01-01").unwrap();
    let claims = parse_claims(t, as_of).unwrap();
    let r = lead_interval(&claims, as_of);
    assert_eq!(
        (r.short_hits, r.short_n, r.long_hits, r.long_n),
        (1, 2, 0, 1)
    );
    assert!(r.short_lower < 0.5 && r.short_upper > 0.5);
    assert_eq!(r.long_lower, 0.0);
}
