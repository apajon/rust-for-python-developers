#![allow(unused_variables, dead_code)]
use std::collections::HashMap;
pub struct Measurement {
    pub id: u32,
    pub value: f64,
    pub timestamp_ns: u64,
}
#[derive(Debug, PartialEq)]
pub enum Outcome {
    Inserted,
    Updated,
    Ignored,
    Invalid,
}
pub struct Registry {
    data: HashMap<u32, Measurement>,
}
impl Registry {
    pub fn new() -> Self {
        todo!()
    }
    pub fn get(&self, id: u32) -> Option<&Measurement> {
        todo!()
    }
    pub fn push(&mut self, m: Measurement) -> Outcome {
        todo!()
    }
    pub fn ingest(&mut self, batch: Vec<Measurement>) -> Vec<Outcome> {
        todo!()
    }
}
