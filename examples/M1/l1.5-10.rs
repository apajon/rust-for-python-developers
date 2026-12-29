let mut sample = (12_u32, 23.5_f64, true);
sample.1 += 0.5;
let (id, temperature, valid) = sample;
println!("{id}: {temperature}, {valid}");
let (_, t, _) = sample;
println!("{t}");
