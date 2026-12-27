struct Measurement { id:u32, value:f64, timestamp_ns:u64 }
impl Measurement {
    fn new(id:u32, value:f64, timestamp_ns:u64)->Self {
        Self { id, value, timestamp_ns }
    }
    fn get(&self)->f64 { self.value }
    fn update(&mut self, value:f64, t:u64) {
        self.value=value;
        self.timestamp_ns=t;
    }
}
fn main() {
    let mut m=Measurement::new(12,20.0,10);
    m.update(21.0,11);
    assert_eq!((m.id,m.get(),m.timestamp_ns),(12,21.0,11));
}
