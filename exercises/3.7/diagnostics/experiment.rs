fn main() {
    struct G;
    impl Drop for G {
        fn drop(&mut self) {}
    }
    let mut g = G;
    g.drop();
}
