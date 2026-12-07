use timelineaudit::{parse_claims, parse_date, pooling_rates, pooling_spread_ci};

fn row(id: &str, class: &str, outcome: &str) -> String {
    format!("{id}\ts\t{class}\t2025-01-01\t2025-06-30\t-\t{outcome}\thttps://example.org/x\n")
}

#[test]
fn three_poolings_differ() {
    // class rates 1, 0, 0, 1 over 5 claims: per claim 0.4, mean 0.5, median 0.5
    let text = [
        row("a", "capability", "2025-06-30"),
        row("b", "economy", "-"),
        row("c", "economy", "-"),
        row("d", "deployment", "-"),
        row("e", "safety", "2025-06-30"),
    ]
    .concat();
    let as_of = parse_date("2026-01-01").unwrap();
    let claims = parse_claims(&text, as_of).unwrap();
    let all: Vec<_> = claims.iter().collect();
    let r = pooling_rates(&all, as_of);
    assert_eq!(r.per_claim, 0.4);
    assert!((r.mean_of_classes - 0.5).abs() < 1e-12);
    assert_eq!(r.median_of_classes, 0.5);
    assert!((r.max_minus_min - 0.1).abs() < 1e-12);
}

#[test]
fn unclear_not_scored_and_empty_is_nan() {
    let as_of = parse_date("2026-01-01").unwrap();
    let claims = parse_claims(&row("a", "capability", "-"), as_of).unwrap();
    let all: Vec<_> = claims.iter().collect();
    let r = pooling_rates(&all, as_of);
    assert_eq!(r.per_claim, 0.0);
    let none: Vec<&timelineaudit::Claim> = Vec::new();
    assert!(pooling_rates(&none, as_of).max_minus_min.is_nan());
}

#[test]
fn ci_is_seeded() {
    let text = [
        row("a", "capability", "2025-06-30"),
        row("b", "economy", "-"),
        row("c", "economy", "2025-06-30"),
    ]
    .concat();
    let as_of = parse_date("2026-01-01").unwrap();
    let claims = parse_claims(&text, as_of).unwrap();
    assert_eq!(
        pooling_spread_ci(&claims, as_of, 200, 7),
        pooling_spread_ci(&claims, as_of, 200, 7)
    );
}
