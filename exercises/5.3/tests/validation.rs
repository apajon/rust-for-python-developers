use lab_5_3::*;
#[test]
fn messages() {
    fn show(e: &dyn std::error::Error) -> String {
        e.to_string()
    }
    assert_eq!(show(&Failure::Missing(12)), "missing key 12");
    assert_eq!(show(&Failure::Duplicate(4)), "duplicate key 4");
    assert_eq!(show(&Failure::NonFinite), "nonfinite value");
}
#[test]
fn valid() {
    assert_eq!(finite(-2.), Ok(-2.));
    assert!(finite(-0.).unwrap().is_sign_negative());
}
#[test]
fn rejected() {
    for x in [f64::INFINITY, f64::NAN, f64::NEG_INFINITY] {
        assert_eq!(finite(x), Err(Failure::NonFinite));
    }
}
