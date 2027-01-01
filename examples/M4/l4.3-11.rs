fn main() {
    let value = Constant(2.5);
    let alarm = Flag { source: value, limit: 2.0 };
    let raw: f64 = alarm.source.read();
    let high: bool = alarm.read();
    println!("{raw} {high}");
}
