fn prefix<'a>(line: &'a str, sep: &str) -> &'a str {
    match line.split_once(sep) {
        Some((head, _)) => head,
        None => line,
    }
}
fn main() {
    let line = String::from("imu::42");
    let name = {
        let sep = String::from("::");
        prefix(&line, &sep)
    };
    assert_eq!(name, "imu");
    assert_eq!(prefix(&line, "/"), "imu::42");
    assert_eq!(prefix(&line, ""), "");
}
