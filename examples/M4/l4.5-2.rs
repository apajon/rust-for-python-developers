let old = 255_u8;
let next = old.wrapping_add(1);
println!("différent {}", next != old);
println!("supérieur {}", next > old);
