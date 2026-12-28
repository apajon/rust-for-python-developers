use lab_3_2::*;
#[test]
fn prefix() {
    assert_eq!(consume(String::from("A")), "sensor/A");
    assert_eq!(consume(String::new()), "sensor/");
}
#[test]
fn reuse() {
    let mut s = String::with_capacity(32);
    s.push_str("X");
    let p = s.as_ptr();
    let s = annotate(s);
    assert_eq!(s, "X/raw");
    assert_eq!(p, s.as_ptr());
}
#[test]
fn handoff() {
    let id = 12;
    let name = String::from("joint");
    let p = name.as_ptr();
    let (key, out) = route(id, name);
    assert_eq!(key, id);
    assert_eq!(out, "joint");
    assert_eq!(p, out.as_ptr());
}
