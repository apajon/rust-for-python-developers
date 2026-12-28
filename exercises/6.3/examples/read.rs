use state_core::{Data, insert};
fn main() {
    let mut d = Data::new();
    insert(&mut d, 1, 2.).unwrap();
    println!("{:?}", d.get(&1));
    #[cfg(feature = "diagnostics")]
    println!("count={}", state_core::count(&d));
}
