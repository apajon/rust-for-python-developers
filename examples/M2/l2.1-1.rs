#[derive(Debug)]
struct Point { x: f64, y: f64 }
fn main() {
    let x = 0.5;
    let p = Point { x, y: 1.0 }; // x is short for x: x
    println!("{p:?}");
}
