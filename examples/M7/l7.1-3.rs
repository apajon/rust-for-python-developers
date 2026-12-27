fn evaluate<F: Fn(f64) -> bool>(x: f64, rule: F) -> bool {
    rule(x)
}
let limit = 1.5;
let above = |x: f64| x > limit;
println!("{}", evaluate(2.0, above));
