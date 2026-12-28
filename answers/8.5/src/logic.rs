#[derive(Debug, PartialEq)]
pub enum Failure {
    NonFinite,
}
pub fn finite(x: f64) -> Result<f64, Failure> {
    if x.is_finite() {
        Ok(x)
    } else {
        Err(Failure::NonFinite)
    }
}
