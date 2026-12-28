pub fn energy(xs: &[f64]) -> f64 {
    xs.iter().map(|x| x * x).sum()
}
