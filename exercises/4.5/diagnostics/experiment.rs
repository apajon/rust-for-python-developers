fn main() {
    mod state {
        pub struct Slot {
            value: bool,
        }
        pub fn new() -> Slot {
            Slot { value: false }
        }
    }
    let mut s = state::new();
    s.value = true;
}
