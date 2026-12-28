fn main() {
    fn store<F: Fn() + 'static>(_: F) {}
    let name = String::from("axis");
    store(|| println!("{name}"));
}
