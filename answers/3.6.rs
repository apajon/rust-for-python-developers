pub fn first<'a>(name: &'a str, prefix: &str) -> (&'a str, bool) {
    (name, name.starts_with(prefix))
}
pub fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}
pub fn build(id: u32) -> String {
    format!("sensor/{id}")
}
