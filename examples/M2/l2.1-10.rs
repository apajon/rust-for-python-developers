#[derive(Debug)]
struct Sample {
    sensor_id: u32,
    value: f64,
    timestamp_ns: u64,
}

fn main() {
    let mut first = Sample {
        sensor_id: 12,
        value: 20.0,
        timestamp_ns: 5,
    };
    let second = Sample { value: 21.5, ..first };
    first.value = 19.0;
    println!("{first:?}");
    println!("{second:?}");
}
