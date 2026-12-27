struct Counter { n: u64 }
impl Counter {
    fn new() -> Self { Self { n: 0 } }
    fn get(&self) -> u64 { self.n }
    fn tick(&mut self) { self.n += 1; }
}
