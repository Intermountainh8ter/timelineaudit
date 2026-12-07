use timelineaudit::{lead_exact, parse_claims, parse_date};

fn row(id: &str, made: &str, due: &str, outcome: &str) -> String {
    format!("{id}\ts\tcapability\t{made}\t{due}\t-\t{outcome}\thttps://example.org/x\n")
}

#[test]
fn matches_hand_computed_fisher() {
    // short 2 of 4, long 3 of 6: P(X=2) = 100/210 is the mode, so two-sided is 1
    let mut t = Vec::new();
    for i in 0..4 {
        let o = if i < 2 { "2025-06-30" } else { "-" };
        t.push(row(&format!("s{i}"), "2025-04-03", "2025-06-30", o));
    }
    for i in 0..6 {
        let o = if i < 3 { "2025-12-31" } else { "-" };
        t.push(row(&format!("l{i}"), "2025-04-03", "2025-12-31", o));
    }
    let as_of = parse_date("2026-01-01").unwrap();
    let claims = parse_claims(&t.concat(), as_of).unwrap();
    let r = lead_exact(&claims, as_of);
    assert_eq!(
        (r.short_hits, r.short_n, r.long_hits, r.long_n),
        (2, 4, 3, 6)
    );
    assert!((r.p_one_sided - (100.0 + 50.0 + 5.0) / 210.0).abs() < 1e-9);
    assert!((r.p_two_sided - 1.0).abs() < 1e-9);
}

#[test]
fn empty_group_is_nan() {
    let as_of = parse_date("2026-01-01").unwrap();
    let claims = parse_claims(&row("a", "2025-04-03", "2025-06-30", "2025-06-30"), as_of).unwrap();
    assert!(lead_exact(&claims, as_of).p_one_sided.is_nan());
}
