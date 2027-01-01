use signals::{Bus, Signal};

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

fn main() {
    let mut signal = Signal::new(false);
    let mut bus = Bus::default();
    bus.on(|e| println!("{} v{} {:?}", e.write, e.version, e.kind));
    let limit = 3.0;
    let mut calls = 0;
    replay(
        &[4.0, f64::NAN, 4.0, 0.0],
        |x| {
            calls += 1;
            x > limit
        },
        &mut signal,
        &mut bus,
    );
    println!("calls={calls} {:?}", signal.snapshot());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_or_empty() {
        let mut s = Signal::new(true);
        let mut bus = Bus::default();
        bus.on(|_| panic!("unexpected event"));
        for xs in [&[][..], &[f64::NAN, f64::INFINITY, f64::NEG_INFINITY]] {
            replay(xs, |_| panic!("unexpected call"), &mut s, &mut bus);
            assert_eq!(s.snapshot(), (true, 0, 0));
        }
    }

    #[test]
    fn order_and_repeats() {
        let mut s = Signal::new(false);
        let mut bus = Bus::default();
        let mut seen = Vec::new();
        replay(
            &[4., f64::NAN, 4., 3.],
            |x| {
                seen.push(x);
                x > 3.
            },
            &mut s,
            &mut bus,
        );
        assert_eq!(seen, [4., 4., 3.]);
        assert_eq!(s.snapshot(), (false, 3, 2));
        replay(&[8.], |x| x > 10., &mut s, &mut bus);
        assert_eq!(s.snapshot(), (false, 4, 2));
    }
}
