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
        logic::notify(cb.map(|f| move |v: u64| f.call1(py, (v,)).map(|_| ())), n)
    }
}
#[pymodule]
fn atelier_native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("LESSON", "8.7")?;
    m.add_class::<Signal>()?;
    Ok(())
}
