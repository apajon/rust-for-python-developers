#![allow(unused_variables, dead_code)]
use std::collections::HashMap;
pub type Map = HashMap<String, f64>;
pub fn find<'a>(m: &'a Map, k: &str) -> Option<&'a f64> {
    todo!()
}
pub fn require<'a>(m: &'a Map, k: &str) -> Result<&'a f64, &'static str> {
    todo!()
}
pub fn positive(x: i32) -> Result<u32, &'static str> {
    todo!()
}
