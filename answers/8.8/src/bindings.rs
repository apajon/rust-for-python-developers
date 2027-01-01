use crate::logic;
use pyo3::prelude::*;
#[pyfunction]
fn norm(x: f64, y: f64) -> f64 {
    logic::norm(x, y)
}
use pyo3::exceptions::PyValueError;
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
        if !f.bind(py).is_callable() {
            return Err(pyo3::exceptions::PyTypeError::new_err("expected callable"));
        }
        self.cb = Some(f);
        Ok(())
    }
    fn clear(&mut self) {
        self.cb = None;
    }
    fn emit(slf: Py<Self>, py: Python<'_>, n: u64) -> PyResult<()> {
        let cb = {
            let state = slf.try_borrow(py)?;
            state.cb.as_ref().map(|f| f.clone_ref(py))
        };
        if let Some(f) = cb {
            f.call1(py, (n,))?;
        }
        Ok(())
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
