#[pyfunction]
fn notify(py:Python<'_>,f:Py<PyAny>,n:u64)->PyResult<()> {
    f.call1(py,(n,))?;
    Ok(())
}
