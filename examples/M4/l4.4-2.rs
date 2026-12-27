trait Gain { fn apply(&self, x: f64) -> f64; }
struct Scale(f64);
struct Bias(f64);
impl Gain for Scale {
    fn apply(&self, x: f64) -> f64 { x * self.0 }
}
impl Gain for Bias {
    fn apply(&self, x: f64) -> f64 { x + self.0 }
}
fn run(stages: &[&dyn Gain], mut x: f64) -> f64 {
    for stage in stages { x = stage.apply(x); }
    x
}
