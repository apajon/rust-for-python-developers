fn main() {
    #[derive(Debug)]
    struct Failure;
    impl std::error::Error for Failure {}
}
