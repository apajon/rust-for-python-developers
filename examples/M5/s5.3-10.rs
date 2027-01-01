impl std::fmt::Display for LimitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Reversed => f.write_str("reversed bounds"),
            Self::NonFinite => f.write_str("nonfinite bound"),
        }
    }
}
#[test]
fn reasons() {
    assert!(matches!(bounds(3., 1.), Err(LimitError::Reversed)));
    assert!(matches!(bounds(f64::NAN, 1.), Err(LimitError::NonFinite)));
    assert_eq!(bounds(2., 2.).unwrap(), (2., 2.));
}
#[test]
fn wording() {
    assert_eq!(LimitError::Reversed.to_string(), "reversed bounds");
    assert_eq!(LimitError::NonFinite.to_string(), "nonfinite bound");
}
