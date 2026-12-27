let line = String::from("é:25");
println!("{} {}", line.len(), line.chars().count());
println!("{:?}", line.get(0..1));
println!("{:?}", line.get(0..2));
