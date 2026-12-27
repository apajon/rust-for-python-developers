let scale = Scale(2.0);
let bias = Bias(1.0);
let steps: [&dyn Gain; 2] = [&scale, &bias];
println!("{}", run(&steps, 3.0));
