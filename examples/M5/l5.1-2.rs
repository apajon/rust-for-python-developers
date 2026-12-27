use std::collections::HashMap;
#[derive(Debug)]
enum ReadError { Missing(u32), Invalid(u32) }

fn required(data: &HashMap<u32, f64>, id: u32)
    -> Result<f64, ReadError>
{
    match data.get(&id) {
        None => Err(ReadError::Missing(id)),
        Some(v) if !v.is_finite() => Err(ReadError::Invalid(id)),
        Some(v) => Ok(*v),
    }
}
