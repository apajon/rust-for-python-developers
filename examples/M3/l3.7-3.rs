struct Guard;
impl Drop for Guard {
    fn drop(&mut self) { println!("release"); }
}
fn main() {
    let guard = Guard;
    guard.drop();
}
