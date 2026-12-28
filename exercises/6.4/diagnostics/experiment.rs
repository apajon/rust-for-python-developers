fn main() {
    mod state {
        #[derive(Default)]
        pub struct Registry {
            data: u32,
        }
    }
    let mut r = state::Registry::default();
    r.data = 7;
}
