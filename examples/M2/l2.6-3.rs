fn energy(xs: &[f64]) -> f64 {
    xs.iter()
        .copied()
        .filter(|x| *x >= 0.0)
        .map(|x| x * x)
        .sum()
}
