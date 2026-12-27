pub type Point = (f64, f64);
pub fn segment(previous: Option<Point>, current: Point) -> Option<f64> {
    if let Some((x, y)) = previous {
        Some((current.0 - x).hypot(current.1 - y))
    } else {
        None
    }
}
pub fn length(points: &[Point]) -> f64 {
    let mut prev = None;
    let mut total = 0.;
    for &p in points {
        if let Some(d) = segment(prev, p) {
            total += d;
        }
        prev = Some(p);
    }
    total
}
