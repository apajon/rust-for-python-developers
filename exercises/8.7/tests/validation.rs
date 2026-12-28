use atelier_native::logic::*;
#[test]
fn absent() {
    assert_eq!(notify::<fn(u64) -> Result<(), u8>, u8>(None, 1), Ok(()));
}
#[test]
fn present() {
    let mut seen = 0;
    let r = notify(
        Some(|v| {
            seen = v;
            Ok::<(), u8>(())
        }),
        7,
    );
    assert_eq!(r, Ok(()));
    assert_eq!(seen, 7);
}
#[test]
fn error() {
    assert_eq!(notify(Some(|_| Err("failed")), 1), Err("failed"));
}
