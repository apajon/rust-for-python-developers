use std::collections::HashMap;
fn read(data: &HashMap<u32, f64>, id: u32) -> f64 {
    data.get(&id).copied().unwrap_or_default()
}
