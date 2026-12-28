use state_core::Registry;
fn main() {
    let mut r = Registry::new();
    r.insert(1, 2.).unwrap();
    println!("{:?}", r.get(1));
}
