struct Sample {
    id: u32,
    value: f64,
}
fn main() {
    let id = 12;
    let sample = Sample { value: 20.0, id };
    let Sample { id: channel, value } = sample;
    println!("channel {channel} = {value}");
}
