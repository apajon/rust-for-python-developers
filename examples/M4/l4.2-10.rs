trait Identified {
    fn id(&self) -> u32;
}
struct Encoder(u32);
impl Encoder {
    fn id(&self) -> u32 { self.0 }
}
fn number<T: Identified>(device: &T) -> u32 {
    device.id()
}
fn main() {
    let e = Encoder(12);
    println!("{}", e.id());
    println!("{}", number(&e));
}
