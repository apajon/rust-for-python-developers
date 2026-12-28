use lab_3_1::*;
#[test]
fn empty() {
    let s = String::with_capacity(64);
    assert_eq!(inspect(&s), (size_of::<String>(), 0, s.capacity()));
}
#[test]
fn unicode() {
    let mut s = String::from("A");
    assert_eq!(grow(&mut s, "é"), 3);
    assert_eq!(s, "Aé");
    assert_eq!(grow(&mut s, ""), 3);
}
#[test]
fn growth() {
    let mut s = String::new();
    let before = inspect(&s);
    grow(&mut s, "robot");
    let after = inspect(&s);
    assert_eq!(before.0, after.0);
    assert_eq!(after.1, 5);
    assert!(after.2 >= 5);
}
#[test]
fn array() {
    assert_eq!(inline_bytes(), 48);
}
