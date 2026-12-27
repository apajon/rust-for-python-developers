pub fn length(points: &[(f64, f64)]) -> f64 {
    points
        .windows(2)
        .map(|w| {
            let (x, y) = w[0];
            let (a, b) = w[1];
            (a - x).hypot(b - y)
        })
        .sum()
}
pub fn correct(values: &mut [f64], offset: f64) {
    for x in values {
        *x += offset;
    }
}
pub fn drain_reverse(values: &mut Vec<i32>) -> Vec<i32> {
    let mut out = Vec::new();
    while let Some(x) = values.pop() {
        out.push(x);
    }
    out
}
