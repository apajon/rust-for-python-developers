#[pyclass]
struct Meter { value:f64 }
#[pymethods]
impl Meter {
    #[new]
    fn new(value:f64)->Self { Self { value } }
    #[getter]
    fn value(&self)->f64 { self.value }
}
