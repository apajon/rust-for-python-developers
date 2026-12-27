use pyo3::prelude::*;

#[pyfunction]
fn ping() -> u32 { 7 }

#[pymodule]
fn atelier_native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(ping, m)?)?;
    Ok(())
}
