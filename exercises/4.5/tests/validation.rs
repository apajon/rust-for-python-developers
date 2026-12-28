use lab_4_5::*;
#[test]
fn sequence() {
    let mut s = state::SampleSlot::new(false);
    assert_eq!(s.version(), 0);
    for (v, n) in [(true, 1), (true, 1), (false, 2)] {
        s.set(v);
        assert_eq!((*s.get(), s.version()), (v, n));
    }
}
#[test]
fn text() {
    let mut s = state::SampleSlot::new(String::from("X"));
    let p = s.get().as_ptr();
    s.set("X".into());
    assert_eq!(s.get().as_ptr(), p);
    s.set("Y".into());
    assert_eq!(s.version(), 1);
    assert_eq!(s.get(), "Y");
}
#[test]
fn opaque() {
    struct Token(u8);
    let s = state::SampleSlot::new(Token(8));
    assert_eq!((s.get().0, s.version()), (8, 0));
}
