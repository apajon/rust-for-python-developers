use std::collections::HashMap;
pub type Map = HashMap<String, f64>;
pub fn find<'a>(m: &'a Map, k: &str) -> Option<&'a f64> {
    m.get(k)
}
pub fn require<'a>(m: &'a Map, k: &str) -> Result<&'a f64, &'static str> {
    find(m, k).ok_or("missing")
}
pub fn positive(x: i32) -> Result<u32, &'static str> {
    match u32::try_from(x) {
        Ok(0) => Err("zero"),
        Ok(n) => Ok(n),
        Err(_) => Err("negative"),
    }
}
