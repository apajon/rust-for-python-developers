use crate::logic;
use pyo3::prelude::*;
#[pyfunction]
fn byte_count(label: &str) -> usize {
    logic::byte_count(label)
}
#[pyfunction]
fn scale(xs: Vec<f64>, gain: f64) -> Vec<f64> {
    logic::scale(xs, gain)
}
#[pymodule]
fn atelier_native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("LESSON", "8.3")?;
    m.add_function(wrap_pyfunction!(byte_count, m)?)?;
    m.add_function(wrap_pyfunction!(scale, m)?)?;
    Ok(())
}
