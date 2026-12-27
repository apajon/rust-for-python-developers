// examples/read.rs
use state_core::Counter;
fn main() {
    let mut n = Counter::default();
    n.advance();
    println!("{}", n.value());
}
