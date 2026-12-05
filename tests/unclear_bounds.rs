use timelineaudit::{parse_claims, parse_date, unclear_bounds};

fn row(id: &str, class: &str, outcome: &str) -> String {
    format!("{id}\ts\t{class}\t2025-01-01\t2025-06-30\t-\t{outcome}\thttps://example.org/x\n")
}

#[test]
fn unclear_is_bounded_both_ways() {
    let text = [
        row("a", "capability", "2025-06-30"),
        row("b", "capability", "-"),
        row("c", "capability", "unclear"),
        row("d", "capability", "unclear"),
        row("e", "economy", "2025-06-30"),
        row("f", "deployment", "-"),
    ]
    .concat();
    let as_of = parse_date("2026-01-01").unwrap();
    let claims = parse_claims(&text, as_of).unwrap();
    let rows = unclear_bounds(&claims, as_of);
    let cap = rows.iter().find(|r| r.name == "class:capability").unwrap();
    assert_eq!((cap.n_unclear, cap.n_resolved), (2, 2));
    assert_eq!(cap.hit_rate, 0.5);
    assert_eq!(cap.hit_rate_unclear_as_hit, 0.75);
    assert_eq!(cap.hit_rate_unclear_as_miss, 0.25);
    let pooled = rows.iter().find(|r| r.name.starts_with("pooled")).unwrap();
    assert_eq!(pooled.hit_rate, 0.5);
}

#[test]
fn empty_group_has_no_rate() {
    let as_of = parse_date("2026-01-01").unwrap();
    let claims = parse_claims(&row("a", "capability", "unclear"), as_of).unwrap();
    let rows = unclear_bounds(&claims, as_of);
    assert!(rows.last().unwrap().hit_rate.is_nan());
}
