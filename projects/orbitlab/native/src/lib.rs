use orbitlab_core::{Change, State};
use pyo3::exceptions::{PyOverflowError, PyRuntimeError, PyTypeError};
use pyo3::prelude::*;
use std::time::SystemTime;

#[pyclass(frozen)]
struct Event(Change);

#[pymethods]
impl Event {
    #[getter]
    fn was_in_shadow(&self) -> bool {
        self.0.was_in_shadow
    }
    #[getter]
    fn in_shadow(&self) -> bool {
        self.0.in_shadow
    }
    #[getter]
    fn version(&self) -> u64 {
        self.0.version
    }
    #[getter]
    fn timestamp_ns(&self) -> u128 {
        self.0.timestamp_ns
    }
}

type Callback = Py<PyAny>;

#[pyclass]
struct EclipseTracker {
    state: State,
    busy: bool,
    groups: [Vec<Callback>; 4],
}

impl EclipseTracker {
    fn add(&mut self, py: Python<'_>, i: usize, cb: Callback) -> PyResult<()> {
        // BEGIN 5
        if !cb.bind(py).is_callable() {
            return Err(PyTypeError::new_err("callable attendu"));
        }
        self.groups[i].push(cb);
        Ok(())
        // END
    }
}

#[pymethods]
impl EclipseTracker {
    #[new]
    fn new(value: bool) -> Self {
        Self {
            state: State::new(value),
            busy: false,
            groups: std::array::from_fn(|_| Vec::new()),
        }
    }
    fn in_shadow(&self) -> bool {
        // BEGIN 4
        self.state.in_shadow()
        // END
    }
    #[getter]
    fn version(&self) -> u64 {
        self.state.version()
    }
    #[getter]
    fn timestamp_ns(&self) -> u128 {
        self.state.timestamp_ns()
    }

    fn on_sample(&mut self, py: Python<'_>, cb: Callback) -> PyResult<()> {
        self.add(py, 0, cb)
    }
    fn on_transition(&mut self, py: Python<'_>, cb: Callback) -> PyResult<()> {
        self.add(py, 1, cb)
    }
    fn on_ingress(&mut self, py: Python<'_>, cb: Callback) -> PyResult<()> {
        self.add(py, 2, cb)
    }
    fn on_egress(&mut self, py: Python<'_>, cb: Callback) -> PyResult<()> {
        self.add(py, 3, cb)
    }

    fn clear(slf: Py<Self>, py: Python<'_>) -> PyResult<()> {
        let old = std::mem::take(&mut slf.try_borrow_mut(py)?.groups);
        drop(old);
        Ok(())
    }

    fn observe(slf: Py<Self>, py: Python<'_>, value: bool) -> PyResult<()> {
        let (event, pending) = {
            let mut s = slf.try_borrow_mut(py)?;
            if s.busy {
                return Err(PyRuntimeError::new_err("appel récursif"));
            }
            let now = SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .map_err(|_| PyRuntimeError::new_err("horloge"))?
                .as_nanos();

            // BEGIN 6
            let e = s
                .state
                .observe(value, now)
                .map_err(|_| PyOverflowError::new_err("version"))?;
            // END

            let mut todo = Vec::new();
            let mut append = |i: usize| {
                for cb in &s.groups[i] {
                    todo.push(cb.clone_ref(py));
                }
            };

            // BEGIN 7
            append(0);
            if e.was_in_shadow != e.in_shadow {
                append(1);
                append(if value { 2 } else { 3 });
            }
            // END

            s.busy = true;
            (e, todo)
        };

        // Release the mutable guard before invoking Python.
        let outcome = (|| -> PyResult<()> {
            let e = Py::new(py, Event(event))?;
            for cb in pending {
                // BEGIN 8
                cb.call1(py, (e.bind(py),))?;
                // END
            }
            Ok(())
        })();

        // BEGIN 9
        slf.try_borrow_mut(py)?.busy = false;
        outcome
        // END
    }
}

#[pymodule]
fn orbitlab_native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<EclipseTracker>()?;
    m.add_class::<Event>()?;
    Ok(())
}
