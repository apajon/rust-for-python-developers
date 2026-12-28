use crate::error::{Failure, finite};
pub type Data = std::collections::HashMap<u32, f64>;
pub fn insert(d: &mut Data, k: u32, x: f64) -> Result<(), Failure> {
    todo!()
}
pub fn update(d: &mut Data, k: u32, x: f64) -> Result<(), Failure> {
    todo!()
}
#[cfg(feature = "diagnostics")]
pub fn count(d: &Data) -> usize {
    todo!()
}
