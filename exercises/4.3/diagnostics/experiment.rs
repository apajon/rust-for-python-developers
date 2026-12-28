fn main() {
    trait Source {
        type Item;
    }
    struct Encoder;
    impl Source for Encoder {
        type Item = u32;
    }
    fn active<S: Source<Item = bool>>(_: S) {}
    active(Encoder);
}
