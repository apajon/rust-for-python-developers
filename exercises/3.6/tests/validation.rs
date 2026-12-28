use lab_3_6::*;
#[test]
fn temporary() {
    let name = String::from("arm/1");
    let result;
    {
        let prefix = String::from("arm");
        result = first(&name, &prefix);
    }
    assert_eq!(result, ("arm/1", true));
    assert_eq!(result.0.as_ptr(), name.as_ptr());
    assert!(!first(&name, "leg").1);
}
#[test]
fn choice() {
    assert_eq!(longer("é", "ab"), "é");
    assert_eq!(longer("x", "arm"), "arm");
    assert_eq!(longer("long", "a"), "long");
}
#[test]
fn owned() {
    assert_eq!(build(12), "sensor/12");
    assert_eq!(build(0), "sensor/0");
}
