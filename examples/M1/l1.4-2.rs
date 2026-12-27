let samples = [2, 4, 9, 3];
let mut i = 0;
let found = loop {
    if i == samples.len() { break false; }
    if samples[i] >= 8 { break true; }
    i += 1;
};
println!("{found}");
