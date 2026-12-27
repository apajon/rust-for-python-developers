// Fragment pour un type Signal avec cb: Option<Py<PyAny>>
fn snapshot(slf: &Py<Signal>, py: Python<'_>)
    -> PyResult<Option<Py<PyAny>>>
{
    let state = slf.try_borrow(py)?;
    Ok(state.cb.as_ref().map(|f| f.clone_ref(py)))
}
