use crate::logic;
use pyo3::prelude::*;
#[pyfunction]
fn norm(x: f64, y: f64) -> f64 {
    logic::norm(x, y)
}
#[pymodule]
fn atelier_native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("LESSON", "8.2")?;
    m.add_function(wrap_pyfunction!(norm, m)?)?;
    Ok(())
}
