use lab_5_1::*;
#[test]
fn absent() {
    let m = Map::new();
    assert_eq!(find(&m, "x"), None);
    assert_eq!(require(&m, "x"), Err("missing"));
}
#[test]
fn present() {
    let m = Map::from([(String::from("x"), 0.), (String::from("bad"), f64::NAN)]);
    let x = find(&m, &String::from("x")).unwrap();
    assert!(std::ptr::eq(x, &m["x"]));
    assert_eq!(require(&m, "x"), Ok(&0.));
    assert!(require(&m, "bad").unwrap().is_nan());
}
#[test]
fn positive_only() {
    assert_eq!(positive(0), Err("zero"));
    assert_eq!(positive(i32::MIN), Err("negative"));
    assert_eq!(positive(7), Ok(7));
}
