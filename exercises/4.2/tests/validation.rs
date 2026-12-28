use lab_4_2::*;
#[test]
fn unbounded() {
    struct Token(u8);
    let s = SampleSlot::new(Token(9));
    assert_eq!(s.get().0, 9);
}
#[test]
fn equal() {
    let mut s = SampleSlot::new(String::from("a"));
    let p = s.get().as_ptr();
    assert!(!s.set_if_changed("a".into()));
    assert_eq!(s.get().as_ptr(), p);
    assert!(s.set_if_changed("b".into()));
    assert_eq!(s.get(), "b");
}
#[test]
fn float() {
    let mut s = SampleSlot::new(f64::NAN);
    assert!(s.set_if_changed(f64::NAN));
    assert!(s.set_if_changed(0.));
    assert!(!s.set_if_changed(-0.));
    assert!(s.get().is_sign_positive());
}
