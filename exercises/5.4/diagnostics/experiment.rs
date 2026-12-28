fn main() {
    use std::collections::HashMap;
    let mut d = HashMap::from([(12, 1.)]);
    let old = d.get(&12);
    d.insert(12, 2.);
    println!("{old:?}");
}
