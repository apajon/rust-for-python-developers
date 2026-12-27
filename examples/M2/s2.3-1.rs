enum State { Disabled, Ready, Fault(u16), Maintenance }
fn may_move(state: &State) -> bool {
    match state {
        State::Ready => true,
        State::Disabled | State::Maintenance => false,
        State::Fault(code) => {
            println!("Défaut {code}");
            false
        }
    }
}
