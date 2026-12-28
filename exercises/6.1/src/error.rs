#[derive(Debug, PartialEq)]
pub enum Failure {
    Missing(u32),
    Duplicate(u32),
    NonFinite,
}
pub(crate) fn finite(x: f64) -> Result<f64, Failure> {
    todo!()
}
