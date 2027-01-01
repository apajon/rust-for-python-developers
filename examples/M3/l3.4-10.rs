fn main() {
    let mut history = vec![20.0_f64, 21.0];
    let previous = history.last().unwrap();
    history.push(22.0);
    println!("{} -> {}", previous, history.last().unwrap());
}
