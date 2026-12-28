use atelier_native::logic::*;
#[test]
fn empty() {
    assert_eq!(energy(&[]), 0.);
}
#[test]
fn mixed() {
    assert_eq!(energy(&[-3., 4.]), 25.);
}
