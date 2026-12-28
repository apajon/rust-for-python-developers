#[derive(Debug, PartialEq)]
pub enum Failure {
    Missing(u32),
    Duplicate(u32),
    NonFinite,
}
impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Missing(i) => write!(f, "missing key {i}"),
            Self::Duplicate(i) => write!(f, "duplicate key {i}"),
            Self::NonFinite => write!(f, "nonfinite value"),
        }
    }
}
impl std::error::Error for Failure {}
pub fn finite(x: f64) -> Result<f64, Failure> {
    if x.is_finite() {
        Ok(x)
    } else {
        Err(Failure::NonFinite)
    }
}
