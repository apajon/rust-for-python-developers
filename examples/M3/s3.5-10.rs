fn directed(
    xs: &mut [u32], from: usize, to: usize,
) -> Option<(&mut u32, &mut u32)> {
    if from == to || from >= xs.len() || to >= xs.len() {
        return None;
    }
    if from < to {
        let (lo, hi) = xs.split_at_mut(to);
        Some((&mut lo[from], &mut hi[0]))
    } else {
        let (lo, hi) = xs.split_at_mut(from);
        Some((&mut hi[0], &mut lo[to]))
    }
}

fn main() {
    let mut bank = [3, 8, 5, 1];
    let Some((src, dst)) = directed(&mut bank, 3, 1) else { return };
    if *src > 0 && *dst < u32::MAX {
        *src -= 1;
        *dst += 1;
    }
    assert_eq!(bank, [3, 9, 5, 0]);
    assert!(directed(&mut bank, 1, 1).is_none());
}
