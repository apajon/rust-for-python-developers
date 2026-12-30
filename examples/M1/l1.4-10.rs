let enabled = true;
let fault = false;
let speed = if enabled && !fault {
    10.0
} else {
    0.0
};
println!("{speed}");
