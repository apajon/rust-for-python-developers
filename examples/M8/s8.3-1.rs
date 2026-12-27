#[pyfunction]
fn scale(mut xs:Vec<f64>,gain:f64)->Vec<f64> {
    for x in &mut xs { *x*=gain; }
    xs
}
// Dans le module avant Ok(())
// m.add_function(wrap_pyfunction!(scale,m)?)?;
// m.add_function(wrap_pyfunction!(byte_count,m)?)?;
