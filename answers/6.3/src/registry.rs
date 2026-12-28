use crate::error::{Failure, finite};
pub type Data = std::collections::HashMap<u32, f64>;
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
#[cfg(feature = "diagnostics")]
pub fn count(d: &Data) -> usize {
    d.len()
}
