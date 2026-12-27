#[pyfunction]
fn attached(xs: Vec<f64>) -> f64 {
    xs.iter().map(|x| x*x).sum()
}
