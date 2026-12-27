trait Identified {
    fn id(&self) -> u32;
}
struct Sensor(u32);
impl Sensor {
    fn id(&self) -> u32 { self.0 }
}
fn same<T: Identified>(a: &T, b: &T) -> bool {
    a.id() == b.id()
}
