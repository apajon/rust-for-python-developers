#[pyclass]
struct Signal { cb:Option<Py<PyAny>> }
#[pymethods]
impl Signal {
    #[new]
    fn new()->Self { Self { cb:None } }
    fn on(&mut self,py:Python<'_>,f:Py<PyAny>)->PyResult<()> {
        if !f.bind(py).is_callable() {
            return Err(pyo3::exceptions::PyTypeError::new_err(
                "callable attendu"));
        }
        self.cb=Some(f);
        Ok(())
    }
    fn clear(&mut self) { self.cb=None; }
    fn emit(slf:Py<Self>,py:Python<'_>,n:u64)->PyResult<()> {
        let f=slf.try_borrow(py)?.cb.as_ref().map(|x| x.clone_ref(py));
        if let Some(cb)=f { cb.call1(py,(n,))?; }
        Ok(())
    }
}
