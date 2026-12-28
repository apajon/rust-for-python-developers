#![allow(unused_variables, dead_code)]
#[derive(Debug, PartialEq)]
pub enum Failure {
    Missing(u32),
    Duplicate(u32),
    NonFinite,
}
use std::collections::HashMap;
pub type Data = HashMap<u32, f64>;
pub fn finite(x: f64) -> Result<f64, Failure> {
    todo!()
}
pub fn get(d: &Data, k: u32) -> Option<&f64> {
    todo!()
}
pub fn insert(d: &mut Data, k: u32, x: f64) -> Result<(), Failure> {
    todo!()
}
pub fn update(d: &mut Data, k: u32, x: f64) -> Result<(), Failure> {
    todo!()
}
