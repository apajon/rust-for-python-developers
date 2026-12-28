pub fn peak(xs: &[i32]) -> Option<i32> {
    xs.iter().copied().max()
}
pub fn offset(xs: &mut [f64], delta: f64) {
    for x in xs {
        *x += delta;
    }
}
pub fn append_first(xs: &mut Vec<i32>) -> bool {
    if let Some(&first) = xs.first() {
        xs.push(first);
        true
    } else {
        false
    }
}
