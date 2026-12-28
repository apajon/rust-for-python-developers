use crate::logic;
use pyo3::prelude::*;
#[pyfunction]
fn energy_attached(xs: Vec<f64>) -> f64 {
    logic::energy(&xs)
}
#[pyfunction]
fn energy(py: Python<'_>, xs: Vec<f64>) -> f64 {
    py.detach(move || logic::energy(&xs))
}
#[pymodule]
fn atelier_native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("LESSON", "8.6")?;
    m.add_function(wrap_pyfunction!(energy_attached, m)?)?;
    m.add_function(wrap_pyfunction!(energy, m)?)?;
    Ok(())
}
