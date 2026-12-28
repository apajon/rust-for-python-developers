use lab_1_4::*;

#[test]
fn bounds() {
    assert_eq!(
        [clamp(-2., 0., 1.), clamp(0.5, 0., 1.), clamp(2., 0., 1.)],
        [0., 0.5, 1.]
    );
}

#[test]
fn even() {
    assert_eq!(sum_even(0), 0);
    assert_eq!(sum_even(6), 12);
    assert_eq!(sum_even(7), 12);
    assert_eq!(sum_even(140000), 4900070000);
}

#[test]
fn steps() {
    assert_eq!(steps_to_target(0., 1.), 0);
    assert_eq!(steps_to_target(1., 0.25), 4);
    assert_eq!(steps_to_target(1., 0.4), 3);
}

#[test]
fn invalid() {
    assert_eq!(steps_to_target(1., 1.), 1);
    assert!(std::panic::catch_unwind(|| steps_to_target(1., 0.)).is_err());
}
