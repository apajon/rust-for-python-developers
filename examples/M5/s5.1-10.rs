use std::num::ParseIntError;
fn limit(raw: Option<&str>) -> Result<Option<u16>, ParseIntError> {
    raw.map(str::parse::<u16>).transpose()
}
fn main() {
    assert_eq!(limit(None), Ok(None));
    assert_eq!(limit(Some("0")), Ok(Some(0)));
    assert!(limit(Some("")).is_err());
    assert!(limit(Some("70000")).is_err());
}
