let n = u8::MAX;
println!("{:?}", n.checked_add(1));
println!("{}", n.saturating_add(1));
println!("{:?}", n.overflowing_add(1));
