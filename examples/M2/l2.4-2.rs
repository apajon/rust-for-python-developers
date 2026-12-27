let samples = [1.7_f64, 1.6, 1.6, 1.9];
let mut previous: Option<f64> = None;
let mut distance = 0.0;
for x in samples {
    if let Some(p) = previous {
        distance += (x - p).abs();
    }
    previous = Some(x);
}
println!("{distance:.2}");
