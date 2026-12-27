struct Packet { source: String, sequence: u64 }
let p = Packet { source: String::from("A"), sequence: 7 };
let name = p.source;
println!("{} {}", name, p.sequence);
// Essaie maintenant let other = p;
