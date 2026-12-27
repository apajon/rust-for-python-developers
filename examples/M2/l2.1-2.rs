fn report() -> (f64, u32, u32) {
    (4.115840, 2, 1)
}
fn main() {
    let (distance, clamped, singular) = report();
    println!("{distance} m, {singular} singularities");
    println!("{clamped} clamped");
}
