fn label([x, y]: [i32; 2]) -> &'static str {
    match (x, y) {
        (0, 0) => "Origin",
        (a, b) if a == b => "Diagonal",
        _ => "Other",
    }
}
fn main() {
    println!("{}", label([0, 0]));
}
