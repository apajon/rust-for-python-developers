let raw = 300_u16;
println!("bas = {}", raw as u8);
println!("contrôlé = {:?}", u8::try_from(raw));
println!("élargi = {}", u32::from(raw));
