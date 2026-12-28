fn main() {
    fn norm(x: f64, y: f64) -> f64 {
        x.hypot(y)
    }
    let _r = norm(3, 4);
}
