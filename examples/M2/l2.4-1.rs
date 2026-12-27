fn difference(last: Option<f64>, x: f64) -> Option<f64> {
    let Some(old) = last else { return None; };
    Some(x - old)
}
