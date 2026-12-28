use lab_2_7::*;
#[test]
fn replace() {
    let mut m = Index::new();
    assert_eq!(put(&mut m, String::from("x"), 0.), None);
    assert_eq!(put(&mut m, String::from("x"), 3.), Some(0.));
    assert_eq!(m["x"], 3.);
}
#[test]
fn lookup() {
    let mut m = Index::new();
    m.insert(String::from("x"), 0.);
    assert_eq!(read(&m, "x"), Some(0.));
    assert_eq!(read(&m, "X"), None);
}
#[test]
fn adjustment() {
    let mut m = Index::new();
    m.insert(String::from("x"), 3.);
    assert!(!adjust(&mut m, "y", 2.));
    assert_eq!(m.len(), 1);
    assert!(adjust(&mut m, "x", -1.));
    assert_eq!(m["x"], 2.);
}
