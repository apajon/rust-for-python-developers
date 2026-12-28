use crate::logic;
use pyo3::prelude::*;
#[pyfunction]
fn ping() -> u32 {
    logic::ping()
}
#[pymodule]
fn atelier_native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("LESSON", "8.1")?;
    m.add_function(wrap_pyfunction!(ping, m)?)?;
    Ok(())
}
