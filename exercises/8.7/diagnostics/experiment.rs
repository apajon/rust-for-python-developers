fn main() {
    fn register<F: Fn() + 'static>(_: F) {}
    let name = String::from("axis");
    register(|| println!("{name}"));
}
