use pyo3::exceptions::PyValueError;
fn validate(x:f64)->PyResult<f64> {
    if x.is_finite() { Ok(x) }
    else { Err(PyValueError::new_err("valeur non finie")) }
}
