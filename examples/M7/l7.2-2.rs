let label = String::from("axe");
let show = move || println!("{label}");
show();
show();

let mut count = 0;
let mut tick = || { count += 1; count };
println!("{} {}", tick(), tick());

let packet = String::from("trame");
let extract = move || packet;
let saved = extract();
println!("{saved}");
