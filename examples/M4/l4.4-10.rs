trait Stage {
    fn run(&self, x: i32) -> i32;
}
struct Double;
impl Stage for Double {
    fn run(&self, x: i32) -> i32 { x * 2 }
}
fn main() {
    let step = Double;
    let view: &dyn Stage = &step;
    println!("{} {}", step.run(3), view.run(3));
}
