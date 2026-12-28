use state_core::*;
#[test]
fn create() {
    let mut d = Data::new();
    assert_eq!(insert(&mut d, 1, 2.), Ok(()));
    assert_eq!(d.get(&1), Some(&2.));
}
#[test]
fn duplicate() {
    let mut d = Data::from([(1, 2.)]);
    assert_eq!(insert(&mut d, 1, 3.), Err(Failure::Duplicate(1)));
    assert_eq!(d[&1], 2.);
}
#[test]
fn modify() {
    let mut d = Data::from([(1, 2.)]);
    assert_eq!(update(&mut d, 1, 3.), Ok(()));
    assert_eq!(d[&1], 3.);
    assert_eq!(update(&mut d, 9, 2.), Err(Failure::Missing(9)));
}
#[test]
fn reject() {
    let mut d = Data::new();
    assert_eq!(insert(&mut d, 1, f64::NAN), Err(Failure::NonFinite));
    assert!(d.is_empty());
}
