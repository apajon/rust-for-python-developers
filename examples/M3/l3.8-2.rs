// Esquisse d’usage à adapter au nom de ton type
let mut state = Label::new(String::from("A"));
println!("{}", state.get());
state.edit().push_str("-1");
let old = state.replace(String::from("B"));
println!("{old} devient {}", state.get());
let last = state.into_inner();
println!("{last}");
