use crate::logic;
use pyo3::prelude::*;
#[pyclass]
struct Signal {
    cb: Option<Py<PyAny>>,
}
#[pymethods]
impl Signal {
    #[new]
    fn new() -> Self {
        Self { cb: None }
    }
    fn on(&mut self, py: Python<'_>, f: Py<PyAny>) -> PyResult<()> {
        todo!()
    }
    fn clear(&mut self) {
        todo!()
    }
    fn emit(slf: Py<Self>, py: Python<'_>, n: u64) -> PyResult<()> {
        todo!()
    }
}
#[pymodule]
fn atelier_native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("LESSON", "8.7")?;
    m.add_class::<Signal>()?;
    Ok(())
}
