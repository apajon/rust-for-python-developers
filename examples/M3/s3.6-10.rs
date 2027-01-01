fn field<'a>(line: &'a str, sep: &str) -> &'a str {
    match line.split_once(sep) {
        Some((name, _)) => name,
        None => line,
    }
}

fn main() {
    let line = String::from("imu:42");
    let name;
    {
        let sep = String::from(":");
        name = field(&line, &sep);
    }
    assert_eq!(name, "imu");
    assert_eq!(field(&line, "/"), "imu:42");
    println!("{name}");
}
