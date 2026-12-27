use lab_0_3::*;

#[test]
fn profile() {
    assert_eq!(checks_enabled(), cfg!(debug_assertions));
}
