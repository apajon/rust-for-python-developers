use crate::logic;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
fn validate(x: f64) -> PyResult<f64> {
    logic::finite(x).map_err(|_| PyValueError::new_err("nonfinite value"))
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
        Ok(Self {
            value: validate(value)?,
        })
    }
    fn set(&mut self, next: f64) -> PyResult<()> {
        self.value = validate(next)?;
        Ok(())
    }
    fn reset(&mut self) {
        self.value = 0.;
    }
}
#[pymodule]
fn atelier_native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("LESSON", "8.5")?;
    m.add_class::<Meter>()?;
    Ok(())
}
