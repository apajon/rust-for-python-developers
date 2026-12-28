#![cfg(feature = "diagnostics")]
use state_core::*;
#[test]
fn distinct() {
    let mut d = Data::new();
    assert_eq!(count(&d), 0);
    insert(&mut d, 1, 0.).unwrap();
    update(&mut d, 1, 2.).unwrap();
    assert_eq!(count(&d), 1);
    insert(&mut d, 2, 3.).unwrap();
    assert_eq!(count(&d), 2);
}
