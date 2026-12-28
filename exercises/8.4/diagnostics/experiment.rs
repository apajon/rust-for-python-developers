fn main() {
    struct Meter(f64);
    impl Meter {
        fn set(&self, x: f64) {
            self.0 = x;
        }
    }
}
