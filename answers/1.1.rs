pub fn correct(start: f64, increment: f64, offset: f64) -> f64 {
    let mut temperature = start;
    temperature += increment;
    temperature += increment;
    let temperature = temperature - offset;
    temperature
}
