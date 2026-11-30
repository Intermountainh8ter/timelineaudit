use timelineaudit::{parse_date, parse_pending, pending_counts};

fn d() -> i64 {
    parse_date("2026-11-30").unwrap()
}

const OK: &str = "# h\na\tcapability\t2026-12-31\tuncheckable\t2026-02-24\thttps://x.org/\tq1\nb\teconomy\t2026-12-31\topen\t-\t-\tq2\nc\tcapability\t2026-12-31\topen\t-\t-\tq3\n";

#[test]
fn counts_by_class_and_status() {
    let c = parse_pending(OK, d()).unwrap();
    assert_eq!(c.len(), 3);
    let n = pending_counts(&c);
    assert_eq!(n[0], ("capability".to_string(), [0, 1, 1]));
    assert_eq!(n[1], ("economy".to_string(), [0, 1, 0]));
}

#[test]
fn evidence_after_as_of_is_rejected() {
    let t = "a\tcapability\t2026-12-31\tresolved\t2026-12-02\thttps://x.org/\tq\n";
    assert!(parse_pending(t, d()).is_err());
}

#[test]
fn unknown_status_and_bad_width_rejected() {
    assert!(parse_pending("a\tc\t2026-12-31\tmaybe\t-\t-\tq\n", d()).is_err());
    assert!(parse_pending("a\tc\t2026-12-31\topen\n", d()).is_err());
}

#[test]
fn committed_file_parses() {
    let t = std::fs::read_to_string("claims/aif-2026-pending.tsv").unwrap();
    let c = parse_pending(&t, d()).unwrap();
    assert!(c.len() >= 3);
    assert!(c.iter().all(|c| c.due_on > d()));
}
