#[derive(Debug, PartialEq)]
pub enum Failure {
    Missing(u32),
    Duplicate(u32),
    NonFinite,
}
use std::collections::{HashMap, hash_map::Entry};
pub type Data = HashMap<u32, f64>;
pub fn finite(x: f64) -> Result<f64, Failure> {
    if x.is_finite() {
        Ok(x)
    } else {
        Err(Failure::NonFinite)
    }
}
pub fn get(d: &Data, k: u32) -> Option<&f64> {
    d.get(&k)
}
pub fn insert(d: &mut Data, k: u32, x: f64) -> Result<(), Failure> {
    let x = finite(x)?;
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
