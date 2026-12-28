pub fn consume(s: String) -> String {
    format!("sensor/{s}")
}
pub fn annotate(mut s: String) -> String {
    s.push_str("/raw");
    s
}
pub fn route(id: u32, name: String) -> (u32, String) {
    (id, name)
}
