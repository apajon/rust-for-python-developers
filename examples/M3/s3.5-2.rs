fn transfer(a: &mut [i32], i: usize, j: usize) -> bool {
    if i == j || i >= a.len() || j >= a.len() { return false; }
    let (left, right) = a.split_at_mut(i.max(j));
    let (src, dst) = if i < j {
        (&mut left[i], &mut right[0])
    } else {
        (&mut right[0], &mut left[j])
    };
    let Some(x) = src.checked_sub(1) else { return false };
    let Some(y) = dst.checked_add(1) else { return false };
    *src = x;
    *dst = y;
    true
}
fn main() {
    let mut a = [2, 5, 9];
    assert!(transfer(&mut a, 2, 0));
    assert_eq!(a, [3, 5, 8]);
    assert!(transfer(&mut a, 0, 2));
    assert_eq!(a, [2, 5, 9]);
    for (mut v, i, j) in [
        ([1, 2], 0, 0), ([1, 2], 1, 2),
        ([i32::MIN, 0], 0, 1), ([0, i32::MAX], 0, 1)
    ] {
        let before = v;
        assert!(!transfer(&mut v, i, j));
        assert_eq!(v, before);
    }
}
