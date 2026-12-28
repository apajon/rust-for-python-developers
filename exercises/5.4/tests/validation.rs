use lab_5_4::*;
#[test]
fn validity() {
    assert_eq!(finite(0.), Ok(0.));
    assert_eq!(finite(f64::NAN), Err(Failure::NonFinite));
}
#[test]
fn lookup() {
    let d = Data::from([(12, 0.)]);
    assert_eq!(get(&d, 12), Some(&0.));
    assert_eq!(get(&d, 7), None);
}
#[test]
fn scenario() {
    let mut d = Data::new();
    assert_eq!(insert(&mut d, 12, 0.), Ok(()));
    assert_eq!(insert(&mut d, 12, 5.), Err(Failure::Duplicate(12)));
    assert_eq!(get(&d, 12), Some(&0.));
    assert_eq!(update(&mut d, 12, 2.), Ok(()));
    assert_eq!(update(&mut d, 12, f64::NAN), Err(Failure::NonFinite));
    assert_eq!(get(&d, 12), Some(&2.));
}
#[test]
fn matrix() {
    let baseline = Data::from([(12, 2.), (99, 7.)]);
    let mut d = baseline.clone();
    for k in [12, 9] {
        for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(insert(&mut d, k, x), Err(Failure::NonFinite));
            assert_eq!(d, baseline);
            assert_eq!(update(&mut d, k, x), Err(Failure::NonFinite));
            assert_eq!(d, baseline);
        }
    }
    assert_eq!(update(&mut d, 9, 1.), Err(Failure::Missing(9)));
    assert_eq!(d, baseline);
    assert_eq!(insert(&mut d, 12, 5.), Err(Failure::Duplicate(12)));
    assert_eq!(d, baseline);
}
#[test]
fn independent() {
    let mut d = Data::from([(99, 7.)]);
    assert_eq!(insert(&mut d, 12, -1.), Ok(()));
    assert_eq!(update(&mut d, 12, 0.), Ok(()));
    assert_eq!(d, Data::from([(99, 7.), (12, 0.)]));
}
