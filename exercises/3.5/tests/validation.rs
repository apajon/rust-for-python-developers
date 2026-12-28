use lab_3_5::*;
#[test]
fn regions() {
    let mut v = [10, 11, 12, 13, 14, 15];
    let (a, b) = pair(&mut v, 2, 4).unwrap();
    *a = 7;
    *b = 19;
    assert_eq!(v, [10, 11, 7, 13, 19, 15]);
}
#[test]
fn invalid() {
    for (i, j) in [(1, 1), (2, 0), (0, 3), (0, usize::MAX)] {
        let mut v = [2, 5, 9];
        assert!(pair(&mut v, i, j).is_none());
        assert!(!transfer(&mut v, i, j));
        assert_eq!(v, [2, 5, 9]);
    }
    assert!(pair(&mut [], 0, 1).is_none());
}
#[test]
fn balance() {
    let mut v = [2, 5, 9];
    assert!(transfer(&mut v, 0, 2));
    assert_eq!(v, [1, 5, 10]);
    assert_eq!(v.iter().sum::<u32>(), 16);
}
#[test]
fn limits() {
    for mut v in [[0, 1], [1, u32::MAX]] {
        let before = v;
        assert!(!transfer(&mut v, 0, 1));
        assert_eq!(v, before);
    }
}
