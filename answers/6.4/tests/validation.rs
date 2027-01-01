use state_core::*;
#[test]
fn empty() {
    let r = Registry::new();
    assert_eq!(r.get(1), None);
}
#[test]
fn zero() {
    let mut r = Registry::default();
    r.insert(1, 0.).unwrap();
    assert_eq!(r.get(1), Some(0.));
    assert_eq!(r.get(2), None);
}
#[test]
fn preserve() {
    let mut r = Registry::new();
    r.insert(1, 1.).unwrap();
    assert_eq!(r.insert(1, 9.), Err(Failure::Duplicate(1)));
    assert_eq!(r.get(1), Some(1.));
    r.update(1, 2.).unwrap();
    assert_eq!(r.update(1, f64::NAN), Err(Failure::NonFinite));
    assert_eq!(r.get(1), Some(2.));
}
#[test]
fn missing() {
    let mut r = Registry::default();
    assert_eq!(r.update(2, 0.), Err(Failure::Missing(2)));
    assert_eq!(r.update(2, f64::INFINITY), Err(Failure::NonFinite));
    assert_eq!(r.get(2), None);
}

#[test]
fn independent_keys() {
    let mut r = Registry::new();
    r.insert(1, 2.0).unwrap();
    r.insert(2, 8.0).unwrap();
    r.update(1, 3.0).unwrap();
    assert_eq!(r.get(1), Some(3.0));
    assert_eq!(r.get(2), Some(8.0));
}

#[test]
fn priority() {
    let mut r = Registry::new();
    r.insert(7, 2.).unwrap();
    assert_eq!(r.update(9, f64::INFINITY), Err(Failure::NonFinite));
    assert_eq!(r.insert(7, f64::NAN), Err(Failure::NonFinite));
    assert_eq!(r.get(7), Some(2.));
    assert_eq!(r.get(9), None);
}
