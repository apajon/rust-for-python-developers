pub fn meters(mm:f64)->f64{mm/100.0}

#[test]
fn one_meter() {
    assert_eq!(meters(1000.0), 1.0);
}
