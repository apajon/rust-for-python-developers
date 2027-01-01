fn make_label() -> impl Fn() -> usize {
    let text = String::from("axis");
    let view = text.as_str();
    move || view.len()
}

fn main() {
    let size = make_label();
    println!("{}", size());
}
