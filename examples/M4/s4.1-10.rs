fn last<T, const N: usize>(a: &[T; N]) -> Option<&T> {
    a.last()
}
fn main() {
    let empty: [String; 0] = [];
    assert!(last(&empty).is_none());
    let labels = [String::from("imu"), String::from("gps")];
    assert_eq!(last(&labels), Some(&labels[1]));
    assert_eq!(labels[1], "gps");
}
