#[derive(Debug)]
enum LimitError { NonFinite, Reversed }

fn bounds(lo: f64, hi: f64) -> Result<(f64, f64), LimitError> {
    if !lo.is_finite() || !hi.is_finite() {
        return Err(LimitError::NonFinite);
    }
    if lo > hi { return Err(LimitError::Reversed); }
    Ok((lo, hi))
}
