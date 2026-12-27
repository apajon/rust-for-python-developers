let metres = f64::from(1250i32) / 1000.0;
const OFFSET: i16 = 25;
const SCALE: f64 = 0.001;
let raw = -1250i16;
let adjusted = i32::from(raw) + i32::from(OFFSET);
let position = f64::from(adjusted) * SCALE;
let index: usize = 1;
println!("{metres} {position} {}", [10,20,30][index]);
