use lab_0_2::*;

#[test]
fn lines() {
    assert_eq!(banner().lines().count(), 3);
}

#[test]
fn exact() {
    assert_eq!(
        banner(),
        "Rust Training\nModule 0: Environment\nStatus: Operational"
    );
}
