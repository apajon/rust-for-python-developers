fn first(values: &[i32]) -> Result<i32, &'static str> {
    values.first().copied().ok_or("empty")
}
#[test]
fn refusal() {
    assert_eq!(first(&[]), Err("empty"));
}
#[test]
#[should_panic(expected = "prepared batch")]
fn broken_assumption() {
    first(&[]).expect("prepared batch must have a first reading");
}
