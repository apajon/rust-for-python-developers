use lab_3_8::*;
#[test]
fn view() {
    let s = String::from("arm");
    let p = s.as_ptr();
    let l = Label::new(s);
    assert_eq!(l.get(), "arm");
    assert_eq!(l.get().as_ptr(), p);
}
#[test]
fn edit() {
    let mut l = Label::new("A".into());
    let before = l.get().len();
    l.edit().push('é');
    assert_eq!(before, 1);
    assert_eq!(l.get(), "Aé");
}
#[test]
fn append() {
    let mut s = String::with_capacity(32);
    s.push('x');
    let p = s.as_ptr();
    let mut l = Label::new(s);
    l.append("-1");
    assert_eq!(l.get(), "x-1");
    assert_eq!(l.get().as_ptr(), p);
}
#[test]
fn replace() {
    let mut l = Label::new("old".into());
    let p = l.get().as_ptr();
    let new = String::from("new");
    let q = new.as_ptr();
    let old = l.replace(new);
    assert_eq!(old, "old");
    assert_eq!(old.as_ptr(), p);
    assert_eq!(l.get().as_ptr(), q);
    assert_eq!(l.replace(String::new()), "new");
    assert!(l.get().is_empty());
}
#[test]
fn extract() {
    let l = Label::new("abc".into());
    let p = l.get().as_ptr();
    let s = l.into_inner();
    assert_eq!(s, "abc");
    assert_eq!(p, s.as_ptr());
}
