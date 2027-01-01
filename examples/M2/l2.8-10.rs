use lab_2_8::{Measurement, Registry};

fn main() {
    let mut registry = Registry::new();
    let stream = [
        (12, 20.0, 5), (12, 21.0, 5), (12, 22.0, 6),
        (12, f64::NAN, 7), (2, 1.0, 0),
    ];
    for (id, value, timestamp_ns) in stream {
        let decision = registry.push(Measurement {
            id, value, timestamp_ns,
        });
        print!("{id} {decision:?} ");
        match registry.get(id) {
            None => println!("empty"),
            Some(m) => println!("{} @ {}", m.value, m.timestamp_ns),
        }
    }
}
