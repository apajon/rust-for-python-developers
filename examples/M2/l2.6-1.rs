let mut values = Vec::with_capacity(3);
values.push(1.0);
values.extend([2.0,3.0]);
let squares: Vec<f64> = values.iter().map(|x| x*x).collect();
println!("{squares:?}");
