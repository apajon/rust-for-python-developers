// src/lib.rs
use pyo3::prelude::*;
#[pyfunction]
fn norm(x:f64,y:f64)->f64 { x.hypot(y) }

#[pymodule]
fn atelier_native(m:&Bound<'_,PyModule>)->PyResult<()> {
    m.add_function(wrap_pyfunction!(norm,m)?)?;
    Ok(())
}
