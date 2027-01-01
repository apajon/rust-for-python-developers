let labels = vec![String::from("x"), String::from("y")];
for label in &labels {
    println!("{label}");
}
let mut moved = Vec::new();
for label in labels {
    moved.push(label);
}
println!("{moved:?}");
