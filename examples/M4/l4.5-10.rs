struct Slot<T> { value: T, version: u64 }
impl<T> Slot<T> {
    fn edit(&mut self) -> &mut T { &mut self.value }
}
fn main() {
    let mut s = Slot { value: false, version: 0 };
    let before = s.version;
    *s.edit() = true;
    if s.version != before {
        println!("refresh");
    }
    println!("{} {}", s.value, s.version);
}
