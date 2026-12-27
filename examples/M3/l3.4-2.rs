fn shift(values: &mut [f64], delta: f64) {
    for value in values {
        *value += delta;
    }
}
let mut q = [1.0, 2.0];
let first = &q[0];
shift(&mut q, 0.25);
println!("avant = {first}");
