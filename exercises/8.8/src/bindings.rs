use crate::logic;
use pyo3::prelude::*;
#[pyfunction]
fn norm(x: f64, y: f64) -> f64 {
    todo!()
}
use pyo3::exceptions::PyValueError;
fn validate(x: f64) -> PyResult<f64> {
    todo!()
}
#[pyclass]
struct Meter {
    #[pyo3(get)]
    value: f64,
}
#[pymethods]
impl Meter {
    #[new]
    fn new(value: f64) -> PyResult<Self> {
        todo!()
    }
    fn set(&mut self, next: f64) -> PyResult<()> {
        todo!()
    }
    fn reset(&mut self) {
        self.value = 0.;
    }
}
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
    m.add("LESSON", "8.8")?;
    m.add_function(wrap_pyfunction!(norm, m)?)?;
    m.add_class::<Meter>()?;
    m.add_class::<Signal>()?;
    Ok(())
}
