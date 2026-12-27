// src/main.rs
mod sensor;
fn main() {
    let position = sensor::read_mm();
    println!("{position} mm");
}
