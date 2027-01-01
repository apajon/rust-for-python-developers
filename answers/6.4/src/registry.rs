use crate::error::{Failure, finite};
type Data = std::collections::HashMap<u32, f64>;
fn insert(d: &mut Data, k: u32, x: f64) -> Result<(), Failure> {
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
fn update(d: &mut Data, k: u32, x: f64) -> Result<(), Failure> {
    let x = finite(x)?;
    let slot = d.get_mut(&k).ok_or(Failure::Missing(k))?;
    *slot = x;
    Ok(())
}
#[derive(Default)]
pub struct Registry {
    data: Data,
}
impl Registry {
    /// Return the number of distinct keys.
    #[cfg(feature = "diagnostics")]
    pub fn count(&self) -> usize {
        self.data.len()
    }
    /// Create an empty registry.
    pub fn new() -> Self {
        Self::default()
    }
    /// Return the stored reading, or None for an unknown key.
    pub fn get(&self, k: u32) -> Option<f64> {
        self.data.get(&k).copied()
    }
    /// Store a finite reading under a new key. Preserve existing readings on error.
    pub fn insert(&mut self, k: u32, x: f64) -> Result<(), Failure> {
        insert(&mut self.data, k, x)
    }
    /// Replace an existing reading. Reject non-finite inputs before checking the key.
    pub fn update(&mut self, k: u32, x: f64) -> Result<(), Failure> {
        update(&mut self.data, k, x)
    }
}
