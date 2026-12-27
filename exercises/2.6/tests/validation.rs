use lab_2_6::*;
#[test]
fn windows() {
    let p = [(3., 4.), (6., 8.), (6., 6.)];
    let v = p.to_vec();
    assert_eq!(length(&p), 7.);
    assert_eq!(length(&v), 7.);
    assert_eq!(length(&p[..1]), 0.);
    assert_eq!(length(&[]), 0.);
}
#[test]
fn range() {
    let mut v = [1., 2., 3., 4.];
    correct(&mut v[1..3], -0.5);
    assert_eq!(v, [1., 1.5, 2.5, 4.]);
    correct(&mut v[..0], 1.);
}
#[test]
fn stack() {
    let mut v = vec![2, 7, 2, 3];
    assert_eq!(drain_reverse(&mut v), [3, 2, 7, 2]);
    assert!(v.is_empty());
    assert!(drain_reverse(&mut v).is_empty());
}
