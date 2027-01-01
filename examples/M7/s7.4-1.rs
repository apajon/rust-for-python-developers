fn replay<F: FnMut(f64) -> bool>(
    raw_samples: &[f64],
    mut rule: F,
    signal: &mut Signal,
    bus: &mut Bus,
) {
    for &x in raw_samples {
        if x.is_finite() {
            signal.set(rule(x), bus);
        }
    }
}
