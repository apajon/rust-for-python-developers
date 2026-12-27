use std::mem::{size_of, size_of_val};
let mut name = String::with_capacity(32);
name.push_str("IMU");
println!("objet {}", size_of::<String>());
println!("taille locale {}", size_of_val(&name));
println!("octets utilisés {}", name.len());
println!("réserve totale {}", name.capacity());
println!("objet {:p}, texte {:p}", &name, name.as_ptr());
