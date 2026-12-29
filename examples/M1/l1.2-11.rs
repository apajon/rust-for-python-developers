let a = 1_u64 << 53;
let b = a + 1;
println!("{} {}", a == b, a as f64 == b as f64);
