use pyo3::prelude::*;
use pyo3::exceptions::{
    PyOverflowError, PyRuntimeError, PyTypeError,
};
use smart_core::{Change, State};
use std::time::SystemTime;

#[pyclass(frozen)]
struct Event(Change);

#[pymethods]
impl Event {
    #[getter]
    fn old_value(&self) -> bool { self.0.old_value }
    #[getter]
    fn new_value(&self) -> bool { self.0.new_value }
    #[getter]
    fn version(&self) -> u64 { self.0.version }
    #[getter]
    fn timestamp_ns(&self) -> u128 { self.0.timestamp_ns }
}

type Callback = Py<PyAny>;

#[pyclass]
struct SmartBool {
    state: State,
    busy: bool,
    groups: [Vec<Callback>; 4],
}

impl SmartBool {
    fn add(&mut self, py: Python<'_>, i: usize, cb: Callback)
        -> PyResult<()> {
        if !cb.bind(py).is_callable() {
            return Err(PyTypeError::new_err("callable attendu"));
        }
        self.groups[i].push(cb);
        Ok(())
    }
}

#[pymethods]
impl SmartBool {
    #[new]
    fn new(value: bool) -> Self {
        Self {
            state: State::new(value),
            busy: false,
            groups: std::array::from_fn(|_| Vec::new()),
        }
    }
    fn get(&self) -> bool { self.state.get() }
    #[getter]
    fn version(&self) -> u64 { self.state.version() }
    #[getter]
    fn timestamp_ns(&self) -> u128 { self.state.timestamp_ns() }

    fn add_on_update(&mut self, py: Python<'_>, cb: Callback)
        -> PyResult<()> { self.add(py,0,cb) }
    fn add_on_change(&mut self, py: Python<'_>, cb: Callback)
        -> PyResult<()> { self.add(py,1,cb) }
    fn add_on_rise(&mut self, py: Python<'_>, cb: Callback)
        -> PyResult<()> { self.add(py,2,cb) }
    fn add_on_fall(&mut self, py: Python<'_>, cb: Callback)
        -> PyResult<()> { self.add(py,3,cb) }

    fn clear(slf: Py<Self>, py: Python<'_>) -> PyResult<()> {
        let old = std::mem::take(&mut slf.try_borrow_mut(py)?.groups);
        drop(old);
        Ok(())
    }

    fn set(slf: Py<Self>, py: Python<'_>, value: bool)
        -> PyResult<()> {
        let (event, pending) = {
            let mut s = slf.try_borrow_mut(py)?;
            if s.busy {
                return Err(PyRuntimeError::new_err("set récursif"));
            }
            let now = SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .map_err(|_| PyRuntimeError::new_err("horloge"))?
                .as_nanos();
            let e = s.state.set(value, now)
                .map_err(|_| PyOverflowError::new_err("version"))?;
            let mut todo = Vec::new();
            let mut append = |i: usize| {
                for cb in &s.groups[i] {
                    todo.push(cb.clone_ref(py));
                }
            };
            append(0);
            if e.old_value != e.new_value {
                append(1);
                append(if value { 2 } else { 3 });
            }
            s.busy = true;
            (e, todo)
        };

        // Aucun garde sur SmartBool pendant les rappels Python.
        let outcome = (|| -> PyResult<()> {
            let e = Py::new(py, Event(event))?;
            for cb in pending {
                cb.call1(py, (e.bind(py),))?;
            }
            Ok(())
        })();
        slf.try_borrow_mut(py)?.busy = false;
        outcome
    }
}

#[pymodule]
fn smartvalue_native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<SmartBool>()?;
    m.add_class::<Event>()?;
    Ok(())
}
