use atelier_native::logic::*;
#[test]
fn accept() {
    assert_eq!(finite(-2.), Ok(-2.));
    assert!(finite(-0.).unwrap().is_sign_negative());
}
#[test]
fn reject() {
    for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(finite(x), Err(Failure::NonFinite));
    }
}
