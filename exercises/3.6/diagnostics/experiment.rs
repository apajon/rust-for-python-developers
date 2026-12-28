fn main() {
    fn bad() -> &'static str {
        let s = String::from("x");
        s.as_str()
    }
}
