use timelineaudit::{class_exact, parse_claims, parse_date};

fn row(id: &str, class: &str, outcome: &str) -> String {
    format!("{id}\ts\t{class}\t2025-01-01\t2025-06-30\t-\t{outcome}\thttps://example.org/x\n")
}

#[test]
fn matches_hand_computed_fisher() {
    // capability 1 of 4, other 4 of 6: P(X<=1) = (5 + 50) / 210
    let mut t = vec![row("c1", "capability", "2025-06-30")];
    for i in 0..3 {
        t.push(row(&format!("c{}", i + 2), "capability", "-"));
    }
    for i in 0..4 {
        t.push(row(&format!("e{i}"), "economy", "2025-06-30"));
    }
    for i in 0..2 {
        t.push(row(&format!("d{i}"), "deployment", "-"));
    }
    let as_of = parse_date("2026-01-01").unwrap();
    let claims = parse_claims(&t.concat(), as_of).unwrap();
    let r = class_exact(&claims, as_of);
    assert_eq!(
        (r.capability_hits, r.capability_n, r.other_hits, r.other_n),
        (1, 4, 4, 6)
    );
    assert!((r.p_one_sided - 55.0 / 210.0).abs() < 1e-9);
    assert!(r.p_two_sided >= r.p_one_sided && r.p_two_sided <= 1.0);
}

#[test]
fn empty_group_is_nan() {
    let as_of = parse_date("2026-01-01").unwrap();
    let claims = parse_claims(&row("a", "capability", "2025-06-30"), as_of).unwrap();
    assert!(class_exact(&claims, as_of).p_one_sided.is_nan());
}
