let mut s = String::with_capacity(32);
s.push_str("axe");
println!("{} {} {}", std::mem::size_of_val(&s),
         s.len(), s.capacity());
