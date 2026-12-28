use lab_4_1::*;
#[test]
fn boolean() {
    let s = SampleSlot::new(false);
    assert!(!*s.get());
    assert!(!s.into_inner());
}
#[test]
fn owned() {
    struct Token(String);
    let t = Token("arm".into());
    let p = t.0.as_ptr();
    let slot = SampleSlot::new(t);
    assert_eq!(slot.get().0, "arm");
    assert_eq!(slot.into_inner().0.as_ptr(), p);
}
#[test]
fn dimensions() {
    assert_eq!(dot(&[], &[]), 0.);
    assert_eq!(dot(&[1., 2.], &[3., 4.]), 11.);
    assert_eq!(dot(&[1., 2., 3.], &[4., -5., 6.]), 12.);
}
