fn main() {
    let mut history = vec![20.0_f64, 21.0];
    let previous = history.last().copied();
    history.push(22.0);
    if let (Some(before), Some(after)) = (previous, history.last()) {
        println!("{before} -> {after}");
        assert_eq!(*after - before, 1.0);
    }
}
