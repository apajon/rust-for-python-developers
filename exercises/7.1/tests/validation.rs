use signals::*;
#[test]
fn pointer() {
    fn square(x: i32) -> i32 {
        x * x
    }
    assert_eq!(apply_ptr(square, -4), 16);
    assert_eq!(apply_ptr(|x| x + 1, 3), 4);
}
#[test]
fn capture() {
    let gain = 3;
    assert_eq!(apply(|x| x * gain, 4), 12);
    assert_eq!(apply(i32::abs, -2), 2);
}
#[test]
fn series() {
    let delta = 2;
    let xs = [3, -1, 3];
    assert_eq!(transform(&xs, |x| x + delta), [5, 1, 5]);
    assert!(transform(&[], |x| x).is_empty());
}

#[test]
fn exactly_once() {
    use std::cell::Cell;
    let calls = Cell::new(0);
    let record = |x| {
        calls.set(calls.get() + 1);
        x
    };
    assert!(transform(&[], record).is_empty());
    assert_eq!(calls.get(), 0);
    assert_eq!(transform(&[4, 4, 0], record), [4, 4, 0]);
    assert_eq!(calls.get(), 3);
}
