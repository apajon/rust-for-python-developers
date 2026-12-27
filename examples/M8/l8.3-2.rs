#[pyfunction]
fn total(samples: Vec<f64>) -> f64 {
    println!("calcul Rust sur {} valeurs", samples.len());
    samples.iter().sum()
}
