pub fn inspect(s: &String) -> (usize, usize, usize) {
    (std::mem::size_of_val(s), s.len(), s.capacity())
}
pub fn grow(s: &mut String, suffix: &str) -> usize {
    s.push_str(suffix);
    s.len()
}
pub fn inline_bytes() -> usize {
    std::mem::size_of::<[f64; 6]>()
}
