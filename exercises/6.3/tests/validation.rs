use state_core::*;
#[test]
fn base() {
    let mut d = Data::new();
    insert(&mut d, 1, 2.).unwrap();
    assert_eq!(d[&1], 2.);
}
#[test]
fn updates() {
    let mut d = Data::from([(1, 0.)]);
    update(&mut d, 1, -2.).unwrap();
    assert_eq!(d[&1], -2.);
}
#[test]
fn refusal() {
    let mut d = Data::new();
    assert_eq!(insert(&mut d, 1, f64::INFINITY), Err(Failure::NonFinite));
    assert!(d.is_empty());
}
#[test]
fn priority() {
    let mut d = Data::from([(7, 2.)]);
    assert_eq!(update(&mut d, 9, f64::INFINITY), Err(Failure::NonFinite));
    assert_eq!(insert(&mut d, 7, f64::NAN), Err(Failure::NonFinite));
    assert_eq!(d, Data::from([(7, 2.)]));
}
