fn main() {
    let xs = vec![1, 2];
    let work = move || xs.len();
    println!("{}", xs.len());
    let _n = work();
}
