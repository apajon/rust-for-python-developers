fn main() {
    enum State {
        Ready,
        Maintenance,
    }
    let _ok = match State::Ready {
        State::Ready => true,
    };
}
