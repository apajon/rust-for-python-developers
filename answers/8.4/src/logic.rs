pub struct Reading {
    value: f64,
}
impl Reading {
    pub fn new(value: f64) -> Self {
        Self { value }
    }
    pub fn get(&self) -> f64 {
        self.value
    }
    pub fn set(&mut self, next: f64) {
        self.value = next;
    }
}
