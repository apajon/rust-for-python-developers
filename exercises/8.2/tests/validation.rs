use atelier_native::logic::*;
#[test]
fn triangle() {
    assert_eq!(norm(3., 4.), 5.);
    assert_eq!(norm(-3., 4.), 5.);
}
#[test]
fn origin() {
    assert_eq!(norm(0., 0.), 0.);
}
#[test]
fn large() {
    assert!(norm(1e200, 1e200).is_finite());
    assert!(norm(1e200, 1e200) > 1e200);
}
