use crate::error::{Failure, finite};
pub type Data = std::collections::HashMap<u32, f64>;

/// Insert a finite reading under a new key.
/// ```
/// use state_core::{Data, insert};
/// let mut d = Data::new();
/// assert_eq!(insert(&mut d, 7, 2.0), Ok(()));
/// assert_eq!(d.get(&7), Some(&2.0));
/// ```
pub fn insert(d: &mut Data, k: u32, x: f64) -> Result<(), Failure> {
    todo!()
}
pub fn update(d: &mut Data, k: u32, x: f64) -> Result<(), Failure> {
    todo!()
}
