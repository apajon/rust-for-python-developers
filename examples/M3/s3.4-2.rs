fn correct(q: &mut [f64]) -> Option<f64> {
    let x = q.first_mut()?;
    let before = *x;
    *x += 0.25;
    Some(*x - before)
}
fn centre(xs: &mut [f64]) {
    if xs.is_empty() { return; }
    let mean = xs.iter().sum::<f64>() / xs.len() as f64;
    for x in xs { *x -= mean; }
}
fn main() {
    assert_eq!(correct(&mut []), None);
    let mut q = [1.0, 3.0];
    assert_eq!(correct(&mut q), Some(0.25));
    assert_eq!(q, [1.25, 3.0]);
    centre(&mut q);
    assert_eq!(q, [-0.875, 0.875]);
    centre(&mut []);
}
