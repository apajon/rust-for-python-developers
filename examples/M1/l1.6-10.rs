let battery = 45_u8;
let mode = match battery {
    0 => "Empty",
    1..=15 => "Low",
    16..=100 => "Normal",
    _ => "Invalid",
};
println!("{mode}");
