fn main() {
    struct M(f64);
    impl M {
        fn set(&mut self) {
            self.0 = 2.;
        }
    }
    let m = M(1.);
    m.set();
}
