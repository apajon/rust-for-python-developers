let raw = 300u16;
let wide = u32::from(raw); // Infaillible
println!("{wide} {:?}", u8::try_from(raw));
