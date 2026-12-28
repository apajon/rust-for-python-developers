#![allow(unused_variables, dead_code)]
#[derive(Debug, PartialEq)]
pub enum Failure {
    Missing(u32),
    Duplicate(u32),
    NonFinite,
}
impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        todo!()
    }
}
impl std::error::Error for Failure {}
pub fn finite(x: f64) -> Result<f64, Failure> {
    todo!()
}
