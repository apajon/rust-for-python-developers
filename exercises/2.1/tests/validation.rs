use lab_2_1::*;
#[test]
fn fields() {
    let r = report((4.1158, 2, 1));
    assert_eq!(
        (r.distance_m, r.singular_count, r.clamped_count),
        (4.1158, 2, 1)
    );
}
#[test]
fn normal() {
    assert!(!needs_review(&report((9., 0, 0))));
}
#[test]
fn alerts() {
    for s in [(0., 0, 1), (0., 2, 0), (0., 1, 1)] {
        assert!(needs_review(&report(s)));
    }
}
