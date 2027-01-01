#[test]
#[cfg(feature = "trace")]
fn with_trace() {
    assert!(describe(7).ends_with('7'));
}
#[test]
#[cfg(not(feature = "trace"))]
fn without_trace() {
    assert!(!cfg!(feature = "trace"));
}
