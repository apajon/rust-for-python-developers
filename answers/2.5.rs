pub fn clean(label: &str) -> &str {
    label.trim()
}
pub fn prefix(label: &str, bytes: usize) -> Option<&str> {
    label.get(..bytes)
}
pub fn identifier(label: &str) -> String {
    format!("sensor/{}", clean(label))
}
