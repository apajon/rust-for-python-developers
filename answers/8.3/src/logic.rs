pub fn byte_count(s: &str) -> usize {
    s.len()
}
pub fn scale(mut xs: Vec<f64>, gain: f64) -> Vec<f64> {
    for x in &mut xs {
        *x *= gain;
    }
    xs
}
