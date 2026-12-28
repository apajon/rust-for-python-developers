fn main() {
    #[cfg(feature = "diagnostics")]
    fn count() -> usize {
        0
    }
    let _n = count();
}
