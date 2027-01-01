#![cfg(feature = "diagnostics")]
use state_core::Registry;

#[test]
fn distinct() {
    let mut r = Registry::new();
    assert_eq!(r.count(), 0);
    r.insert(1, 0.).unwrap();
    assert_eq!(r.count(), 1);
    r.update(1, 2.).unwrap();
    assert_eq!(r.count(), 1);
    r.insert(2, 3.).unwrap();
    assert_eq!(r.count(), 2);
}
