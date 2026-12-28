use lab_2_3::*;
#[test]
fn motion() {
    assert!(may_move(&State::Ready));
    for s in [State::Disabled, State::Fault(0), State::Maintenance] {
        assert!(!may_move(&s));
    }
}
#[test]
fn labels() {
    assert_eq!(label(&State::Ready), "ready");
    assert_eq!(label(&State::Maintenance), "maintenance");
    assert_eq!(label(&State::Disabled), "disabled");
    assert_eq!(label(&State::Fault(99)), "fault");
}
#[test]
fn payload() {
    assert_eq!(fault_or(&State::Fault(0), 8), 0);
    assert_eq!(fault_or(&State::Fault(42), 9), 42);
    assert_eq!(fault_or(&State::Disabled, 8), 8);
}
