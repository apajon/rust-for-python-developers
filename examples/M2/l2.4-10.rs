fn delta(previous: Option<f64>, current: f64) -> Option<f64> {
    match previous {
        None => None,
        Some(old) => Some(current - old),
    }
}

fn main() {
    for previous in [None, Some(0.0), Some(5.0)] {
        println!("{previous:?} -> {:?}", delta(previous, 5.0));
    }
}
