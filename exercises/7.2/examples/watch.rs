use signals::collect_steps;
fn main() {
    let mut flags = [1, 1, 0].into_iter();
    let mut count = 0;
    let values = collect_steps(3, || {
        count += 1;
        flags.next().expect("three samples")
    });
    println!("{values:?} calls={count}");
}
