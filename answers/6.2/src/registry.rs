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
    let x = finite(x)?;
    use std::collections::hash_map::Entry;
    match d.entry(k) {
        Entry::Occupied(_) => Err(Failure::Duplicate(k)),
        Entry::Vacant(e) => {
            e.insert(x);
            Ok(())
        }
    }
}
pub fn update(d: &mut Data, k: u32, x: f64) -> Result<(), Failure> {
    let x = finite(x)?;
    let slot = d.get_mut(&k).ok_or(Failure::Missing(k))?;
    *slot = x;
    Ok(())
}
