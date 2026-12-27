fn positive(x: f64) -> bool { x > 0.0 }
fn accept(x: f64, rule: fn(f64) -> bool) -> bool {
    rule(x)
}
let a = accept(2.0, positive);
let b = accept(2.0, |x| x > 1.0);
println!("{a} {b}");
