use signals::{Bus, Signal};
fn main() {
    let mut bus = Bus::default();
    bus.on(|e| println!("{} v{} {:?}", e.write, e.version, e.kind));
    let mut signal = Signal::new(false);
    for value in [true, true, false] {
        signal.set(value, &mut bus);
    }
    println!("{:?}", signal.snapshot());
}
