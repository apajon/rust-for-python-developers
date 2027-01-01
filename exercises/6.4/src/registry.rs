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
    #[cfg(feature = "diagnostics")]
    pub fn count(&self) -> usize {
        todo!()
    }
    pub fn new() -> Self {
        todo!()
    }
    pub fn get(&self, k: u32) -> Option<f64> {
        todo!()
    }
    pub fn insert(&mut self, k: u32, x: f64) -> Result<(), Failure> {
        todo!()
    }
    pub fn update(&mut self, k: u32, x: f64) -> Result<(), Failure> {
        todo!()
    }
}
