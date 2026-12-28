use signals::*;
#[test]
fn counter() {
    let mut n = 0;
    twice(|| n += 1);
    assert_eq!(n, 2);
}
#[test]
fn consume() {
    let name = String::from("axis");
    let ptr = name.as_ptr();
    let result = once(move || name);
    assert_eq!(result, "axis");
    assert_eq!(result.as_ptr(), ptr);
}
#[test]
fn progress() {
    let mut n = 3;
    assert_eq!(
        collect_steps(3, || {
            n += 2;
            n
        }),
        [5, 7, 9]
    );
    assert_eq!(n, 9);
    assert!(collect_steps(0, || panic!("unexpected call")).is_empty());
}
