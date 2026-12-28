#![allow(unused_variables, dead_code)]
pub struct Measurement {
    pub id: u32,
    value: f64,
    pub timestamp_ns: u64,
}
impl Measurement {
    pub fn new(id: u32, value: f64, timestamp_ns: u64) -> Self {
        todo!()
    }
    pub fn get(&self) -> f64 {
        todo!()
    }
    pub fn update(&mut self, value: f64, timestamp_ns: u64) {
        todo!()
    }
}
