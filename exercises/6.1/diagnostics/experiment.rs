fn main() {
    mod internal {
        fn validate() {}
    }
    internal::validate();
}
