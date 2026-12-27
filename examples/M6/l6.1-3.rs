// src/counting.rs
#[derive(Default)]
pub struct Counter { value: u64 }
impl Counter {
    pub fn value(&self) -> u64 { self.value }
    pub fn advance(&mut self) {
        self.value = self.value.wrapping_add(1);
    }
}
