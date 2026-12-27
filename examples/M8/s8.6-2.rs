#[pyfunction]
fn energy_attached(xs:Vec<f64>)->f64 {
    xs.iter().map(|x| x*x).sum()
}
