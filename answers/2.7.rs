use std::collections::HashMap;
pub type Index = HashMap<String, f64>;
pub fn put(index: &mut Index, id: String, value: f64) -> Option<f64> {
    index.insert(id, value)
}
pub fn read(index: &Index, id: &str) -> Option<f64> {
    index.get(id).copied()
}
pub fn adjust(index: &mut Index, id: &str, delta: f64) -> bool {
    if let Some(v) = index.get_mut(id) {
        *v += delta;
        true
    } else {
        false
    }
}
