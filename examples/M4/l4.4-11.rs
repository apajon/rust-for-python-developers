fn main() {
    let a = Scale(2.0);
    let b = Bias(1.0);
    let steps = [&a, &b];
    println!("{}", run(&steps, 3.0));
}
