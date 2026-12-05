use timelineaudit::{leave_one_out, parse_claims, parse_date};

fn row(id: &str, class: &str, outcome: &str) -> String {
    format!("{id}\ts\t{class}\t2025-01-01\t2025-06-30\t-\t{outcome}\thttps://example.org/x\n")
}

#[test]
fn each_drop_recomputes_both_rates() {
    let text = [
        row("a", "capability", "2025-06-30"),
        row("b", "capability", "-"),
        row("c", "economy", "2025-06-30"),
        row("d", "deployment", "2025-06-30"),
    ]
    .concat();
    let as_of = parse_date("2026-01-01").unwrap();
    let claims = parse_claims(&text, as_of).unwrap();
    let rows = leave_one_out(&claims, as_of);
    assert_eq!(rows.len(), 4);
    let drop_b = rows.iter().find(|r| r.dropped == "b").unwrap();
    assert_eq!(drop_b.capability_hit_rate, 1.0);
    assert_eq!(drop_b.gap_pooled_minus_capability, 0.0);
    let drop_a = rows.iter().find(|r| r.dropped == "a").unwrap();
    assert_eq!(drop_a.capability_hit_rate, 0.0);
    assert_eq!(drop_a.gap_pooled_minus_capability, 1.0);
}

#[test]
fn empty_group_gives_nan() {
    let as_of = parse_date("2026-01-01").unwrap();
    let claims = parse_claims(&row("a", "capability", "2025-06-30"), as_of).unwrap();
    let rows = leave_one_out(&claims, as_of);
    assert!(rows[0].capability_hit_rate.is_nan());
}
