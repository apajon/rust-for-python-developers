#[pyfunction]
fn energy(py:Python<'_>,xs:Vec<f64>)->f64 {
    py.detach(move || xs.iter().map(|x| x*x).sum())
}
