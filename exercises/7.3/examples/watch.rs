use signals::{Bus, Event};
fn main() {
    let mut bus = Bus::default();
    let name = String::from("axis");
    bus.on(move |e| println!("{name} v{}", e.version));
    let mut n = 0;
    bus.on(move |_| {
        n += 1;
        println!("calls={n}");
    });
    for version in [1, 1, 2] {
        bus.emit(&Event { version });
    }
}
