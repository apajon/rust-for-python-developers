pub enum State {
    Disabled,
    Ready,
    Fault(u16),
    Maintenance,
}
pub fn may_move(s: &State) -> bool {
    match s {
        State::Ready => true,
        State::Disabled | State::Fault(_) | State::Maintenance => false,
    }
}
pub fn label(s: &State) -> &'static str {
    match s {
        State::Disabled => "disabled",
        State::Ready => "ready",
        State::Fault(_) => "fault",
        State::Maintenance => "maintenance",
    }
}
pub fn fault_or(s: &State, fallback: u16) -> u16 {
    match s {
        State::Fault(code) => *code,
        _ => fallback,
    }
}
