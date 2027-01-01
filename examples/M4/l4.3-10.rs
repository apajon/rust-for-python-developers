trait Source {
    type Item;
    fn read(&self) -> Self::Item;
}
struct Counter(u32);
impl Source for Counter {
    type Item = u32;
    fn read(&self) -> u32 { self.0 }
}
fn poll<S: Source>(source: &S) -> S::Item {
    source.read()
}
fn main() {
    let n = poll(&Counter(7));
    println!("{}", n + 1);
}
