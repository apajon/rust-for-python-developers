let mut frame = String::from("  Aé");
frame.push(' ');
frame.push_str(":25");
let Some((field, _)) = frame.split_once(':') else { return };
let name = field.trim();
let saved = name.to_owned();
println!("view = {name}");
frame.clear();
println!("saved = {saved}, bytes left = {}", frame.len());
