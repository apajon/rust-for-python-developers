fn pair(a: &str, b: &str) -> Result<(u16, u16), BadField> {
    Ok((field(a, 1)?, field(b, 2)?))
}
fn main() {
    assert_eq!(pair("2", "3").unwrap(), (2, 3));
    for (a, b, column) in [("x", "2", 1), ("1", "x", 2), ("x", "y", 1)] {
        let error = pair(a, b).unwrap_err();
        assert_eq!(error.column, column);
        println!("{} {}", error.column, error.cause);
    }
}
