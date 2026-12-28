use lab_3_7::*;
#[test]
fn explicit() {
    assert_eq!(checkpoints(true), [1, 1, 2]);
}
#[test]
fn implicit() {
    assert_eq!(checkpoints(false), [0, 1, 2]);
}
#[test]
fn exit() {
    let n = std::cell::Cell::new(7);
    assert!(!finish(&n, true));
    assert_eq!(n.get(), 8);
    assert!(finish(&n, false));
    assert_eq!(n.get(), 9);
}
