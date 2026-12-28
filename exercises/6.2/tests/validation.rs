use state_core::*;
#[test]
fn priority() {
    let mut d = Data::from([(7, 2.)]);
    assert_eq!(update(&mut d, 9, f64::INFINITY), Err(Failure::NonFinite));
    assert_eq!(insert(&mut d, 7, f64::NAN), Err(Failure::NonFinite));
    assert_eq!(d, Data::from([(7, 2.)]));
}
#[test]
fn success() {
    let mut d = Data::new();
    insert(&mut d, 7, 2.).unwrap();
    update(&mut d, 7, 3.).unwrap();
    assert_eq!(d[&7], 3.);
}
#[test]
fn missing() {
    let mut d = Data::new();
    assert_eq!(update(&mut d, 7, 0.), Err(Failure::Missing(7)));
    assert!(d.is_empty());
}
