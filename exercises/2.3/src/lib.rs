#![allow(unused_variables, dead_code)]
pub enum State {
    Disabled,
    Ready,
    Fault(u16),
    Maintenance,
}
pub fn may_move(s: &State) -> bool {
    todo!()
}
pub fn label(s: &State) -> &'static str {
    todo!()
}
pub fn fault_or(s: &State, fallback: u16) -> u16 {
    todo!()
}
