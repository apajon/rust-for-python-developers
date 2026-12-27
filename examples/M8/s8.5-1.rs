// Remplacer les méthodes dans #[pymethods]
#[new]
fn new(value:f64)->PyResult<Self> {
    Ok(Self { value:validate(value)? })
}
fn set(&mut self,next:f64)->PyResult<()> {
    self.value=validate(next)?;
    Ok(())
}
// Variante si finite et Failure sont disponibles
// self.value=finite(next).map_err(|e|
//     PyValueError::new_err(e.to_string()))?;
