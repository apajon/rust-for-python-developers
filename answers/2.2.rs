pub struct Measurement {
    pub id: u32,
    value: f64,
    pub timestamp_ns: u64,
}
impl Measurement {
    pub fn new(id: u32, value: f64, timestamp_ns: u64) -> Self {
        Self {
            id,
            value,
            timestamp_ns,
        }
    }
    pub fn get(&self) -> f64 {
        self.value
    }
    pub fn update(&mut self, value: f64, timestamp_ns: u64) {
        self.value = value;
        self.timestamp_ns = timestamp_ns;
    }
}
