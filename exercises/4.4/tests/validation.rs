use lab_4_4::*;
#[test]
fn inversion() {
    assert!(!Inverted(true).read());
    assert!(Inverted(false).read());
}
#[test]
fn dispatch() {
    let a = Fixed(true);
    let b = Inverted(true);
    assert!(read_static(&a));
    assert!(!read_static(&b));
    assert_eq!(read_dyn(&a), read_static(&a));
    assert_eq!(read_dyn(&b), read_static(&b));
}
#[test]
fn mixed() {
    let a = Fixed(true);
    let b = Inverted(true);
    assert_eq!(scan(&[&a, &b, &a]), [true, false, true]);
    assert!(scan(&[]).is_empty());
    assert!(a.0);
}
