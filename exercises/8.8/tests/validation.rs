use atelier_native::logic::*;
#[test]
fn distance() {
    assert_eq!(norm(3., 4.), 5.);
}
#[test]
fn validation() {
    assert_eq!(finite(0.), Ok(0.));
    assert_eq!(finite(f64::NAN), Err(Failure::NonFinite));
}
