use lab_2_4::*;
#[test]
fn absent() {
    assert_eq!(segment(None, (3., 4.)), None);
}
#[test]
fn stationary() {
    assert_eq!(segment(Some((3., 4.)), (3., 4.)), Some(0.));
    assert_eq!(segment(Some((0., 0.)), (3., 4.)), Some(5.));
}
#[test]
fn path() {
    assert_eq!(length(&[]), 0.);
    assert_eq!(length(&[(3., 4.)]), 0.);
    assert_eq!(length(&[(3., 4.), (6., 8.), (6., 6.)]), 7.);
}
