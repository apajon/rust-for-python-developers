use atelier_native::logic::*;
#[test]
fn read() {
    let a = Reading::new(-2.);
    assert_eq!(a.get(), -2.);
}
#[test]
fn write() {
    let mut a = Reading::new(1.);
    a.set(3.);
    assert_eq!(a.get(), 3.);
}
