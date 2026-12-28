use atelier_native::logic::*;
#[test]
fn utf8() {
    assert_eq!(byte_count("Aé"), 3);
    assert_eq!(byte_count(""), 0);
}
#[test]
fn buffer() {
    let v = vec![1., 2.];
    let ptr = v.as_ptr();
    let out = scale(v, -2.);
    assert_eq!(out, [-2., -4.]);
    assert_eq!(ptr, out.as_ptr());
}
#[test]
fn empty() {
    assert!(scale(vec![], 4.).is_empty());
}
