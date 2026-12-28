pub fn square(x: f64) -> f64 {
    x * x
}
pub fn norm_2d(x: f64, y: f64) -> f64 {
    (square(x) + square(y)).sqrt()
}
pub fn distance_2d(x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    norm_2d(x2 - x1, y2 - y1)
}
pub fn calibrated_position(raw: i16, offset: i16) -> f64 {
    let mm = i32::from(raw) + i32::from(offset);
    f64::from(mm) / 1000.
}
