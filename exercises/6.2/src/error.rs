#[derive(Debug, PartialEq)]
pub enum Failure {
    Missing(u32),
    Duplicate(u32),
    NonFinite,
}
pub(crate) fn finite(x: f64) -> Result<f64, Failure> {
    if x.is_finite() {
        Ok(x)
    } else {
        Err(Failure::NonFinite)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_nan() {
        assert_eq!(finite(f64::NAN), Err(Failure::NonFinite));
    }
}
