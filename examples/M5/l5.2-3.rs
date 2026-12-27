#[derive(Debug)]
struct BadField { column: usize, cause: ParseIntError }

fn field(text: &str, column: usize) -> Result<u16, BadField> {
    let n = text.parse::<u16>()
        .map_err(|cause| BadField { column, cause })?;
    Ok(n)
}
