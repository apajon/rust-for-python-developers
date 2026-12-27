let mut samples = Vec::with_capacity(4);
println!("{}", samples.len());
samples.push(2.0_f64);
samples.push(-1.0);
samples.push(4.0);
println!("{:?}", &samples[1..]);
