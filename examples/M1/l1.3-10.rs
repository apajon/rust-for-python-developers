fn shift(mut x: f64, delta: f64) -> f64 {
    x += delta;
    x
}
fn main() {
    let start = 3.0;
    let end = shift(start, 0.5);
    println!("{start} -> {end}");
}
