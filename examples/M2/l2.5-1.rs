let mut label = String::from("A");
label.push_str("é");
let view: &str = &label;
println!("{} {}", view.len(), view.chars().count());
