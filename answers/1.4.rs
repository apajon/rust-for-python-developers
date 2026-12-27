pub fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    if v < lo {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}
pub fn sum_even(max: u32) -> u64 {
    let mut s = 0u64;
    for i in 0..=max {
        if i % 2 != 0 {
            continue;
        }
        s += u64::from(i);
    }
    s
}
pub fn steps_to_target(target: f64, step: f64) -> u32 {
    assert!(target.is_finite() && step.is_finite() && step > 0.0);
    let mut x = 0.0;
    let mut n = 0;
    loop {
        if x >= target {
            break n;
        }
        let next = x + step;
        assert!(next > x, "no progress");
        x = next;
        assert!(n < u32::MAX);
        n += 1;
    }
}
