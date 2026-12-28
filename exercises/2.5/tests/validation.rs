use lab_2_5::*;
#[test]
fn trim() {
    let s = String::from("  A é  ");
    assert_eq!(clean(&s), "A é");
    assert_eq!(clean("  "), "");
    assert_eq!(s, "  A é  ");
}
#[test]
fn bytes() {
    assert_eq!(prefix("Aé", 0), Some(""));
    assert_eq!(prefix("Aé", 1), Some("A"));
    assert_eq!(prefix("Aé", 2), None);
    assert_eq!(prefix("Aé", 3), Some("Aé"));
    assert_eq!(prefix("Aé", 4), None);
}
#[test]
fn owned() {
    let id = {
        let s = String::from("  é  ");
        identifier(&s)
    };
    assert_eq!(id, "sensor/é");
    assert_eq!(identifier(" "), "sensor/");
}
