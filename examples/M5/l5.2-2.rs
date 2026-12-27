use std::num::ParseIntError;
fn explicit(s: &str) -> Result<u16, ParseIntError> {
    let n = match s.parse::<u16>() {
        Ok(x) => x,
        Err(e) => return Err(e),
    };
    Ok(n)
}
fn short(s: &str) -> Result<u16, ParseIntError> {
    let n = s.parse::<u16>()?;
    Ok(n)
}
