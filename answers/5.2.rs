pub fn index(raw: &str) -> Result<usize, &'static str> {
    raw.trim().parse::<usize>().map_err(|_| "index")
}
pub fn read_at(xs: &[f64], raw: &str) -> Result<f64, &'static str> {
    let i = index(raw)?;
    let x = *xs.get(i).ok_or("bounds")?;
    if !x.is_finite() {
        return Err("nonfinite");
    }
    Ok(x)
}
