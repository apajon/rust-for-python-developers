use crate::logic;
use pyo3::prelude::*;
#[pyclass]
struct Meter {
    reading: logic::Reading,
}
#[pymethods]
impl Meter {
    #[new]
    fn new(value: f64) -> Self {
        Self {
            reading: logic::Reading::new(value),
        }
    }
    #[getter]
    fn value(&self) -> f64 {
        self.reading.get()
    }
    fn set(&mut self, next: f64) {
        self.reading.set(next);
    }
    fn reset(&mut self) {
        self.reading.set(0.);
    }
}
#[pymodule]
fn atelier_native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("LESSON", "8.4")?;
    m.add_class::<Meter>()?;
    Ok(())
}
