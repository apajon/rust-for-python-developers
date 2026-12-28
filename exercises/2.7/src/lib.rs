#![allow(unused_variables, dead_code)]
use std::collections::HashMap;
pub type Index = HashMap<String, f64>;
pub fn put(index: &mut Index, id: String, value: f64) -> Option<f64> {
    todo!()
}
pub fn read(index: &Index, id: &str) -> Option<f64> {
    todo!()
}
pub fn adjust(index: &mut Index, id: &str, delta: f64) -> bool {
    todo!()
}
