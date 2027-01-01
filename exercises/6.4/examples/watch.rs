use state_core::Registry;
fn main() {
    let mut r = Registry::new();
    r.insert(7, 0.0).unwrap();
    let before = r.get(7);
    let mut accepted = Vec::new();
    for x in [4.0, f64::NAN, 4.0, 0.0] {
        if r.update(7, x).is_ok() {
            accepted.push(x);
        }
    }
    println!("{before:?} -> {:?}", r.get(7));
    println!("{accepted:?}");
}
