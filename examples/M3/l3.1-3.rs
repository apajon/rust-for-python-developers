let mut names = Vec::with_capacity(2);
let label = String::from("position");
let before = label.as_ptr();
names.push(label);
println!("{before:p} puis {:p}", names[0].as_ptr());
