fn correct(q: &mut [f64]) -> f64 {
    let before = &q[0];
    q[0] += 0.25;
    q[0] - *before
}
fn main() {
    let mut q = [1.0, 3.0];
    println!("{}", correct(&mut q));
}
