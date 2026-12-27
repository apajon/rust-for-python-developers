struct Gauge { mm: i32 }

impl Gauge {
    fn zero() -> Self { Self { mm: 0 } }
    fn meters(&self) -> f64 { f64::from(self.mm) / 1000.0 }
    fn reset(&mut self) { self.mm = 0; }
    fn into_mm(self) -> i32 { self.mm }
}
