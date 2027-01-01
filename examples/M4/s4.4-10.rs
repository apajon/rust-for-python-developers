fn stages() -> Vec<Box<dyn Gain>> {
    vec![Box::new(Scale(2.0)), Box::new(Bias(1.0))]
}
fn main() {
    let mut pipeline = stages();
    fn evaluate(steps: &[Box<dyn Gain>]) -> f64 {
        let mut x = 3.0;
        for step in steps { x = step.apply(x); }
        x
    }
    assert_eq!(evaluate(&pipeline), 7.0);
    pipeline.reverse();
    assert_eq!(evaluate(&pipeline), 8.0);
}
