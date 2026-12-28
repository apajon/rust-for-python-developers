use lab_3_4::*;
#[test]
fn negative() {
    let v = vec![-4, -2, -9];
    assert_eq!(peak(&v), Some(-2));
    assert_eq!(peak(&[]), None);
    assert_eq!(v.len(), 3);
}
#[test]
fn window() {
    let mut a = [1., 2., 3., 4.];
    offset(&mut a[1..3], 0.5);
    assert_eq!(a, [1., 2.5, 3.5, 4.]);
    offset(&mut a[..0], 2.);
}
#[test]
fn append() {
    let mut v = vec![7, 2];
    assert!(append_first(&mut v));
    assert_eq!(v, [7, 2, 7]);
    let mut empty = vec![];
    assert!(!append_first(&mut empty));
    assert!(empty.is_empty());
}
