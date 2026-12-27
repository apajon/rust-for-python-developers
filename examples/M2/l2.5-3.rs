fn label(line: &str) -> &str {
    match line.split_once(':') {
        Some((name, _)) => name.trim(),
        None => line.trim(),
    }
}
let owned = String::from(" angle :12");
println!("{}", label(&owned));
println!("{}", label("position:13"));
