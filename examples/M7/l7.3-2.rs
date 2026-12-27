let prefix = String::from("capteur");
let mut handlers: Vec<Box<dyn FnMut(u64)>> = Vec::new();
handlers.push(Box::new(move |n| println!("{prefix} {n}")));
let mut count = 0;
handlers.push(Box::new(move |_| {
    count += 1;
    println!("appel {count}");
}));
for n in [4, 7] {
    for action in &mut handlers { action(n); }
}
