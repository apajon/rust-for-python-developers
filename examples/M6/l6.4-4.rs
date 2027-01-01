fn main() {
    let mut readings = std::collections::HashMap::new();
    let before = read(&readings, 7);
    readings.insert(7, 0.0);
    let after = read(&readings, 7);
    println!("{before:?} -> {after:?}");
}
