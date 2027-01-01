trait Identified { fn id(&self) -> u32; }
struct Encoder(u32);
struct Camera { serial: u32 }
impl Identified for Encoder {
    fn id(&self) -> u32 { self.0 }
}
impl Identified for Camera {
    fn id(&self) -> u32 { self.serial }
}
fn same<A: Identified, B: Identified>(a: &A, b: &B) -> bool {
    a.id() == b.id()
}
fn main() {
    assert!(same(&Encoder(12), &Camera { serial: 12 }));
    assert!(!same(&Encoder(12), &Camera { serial: 13 }));
}
