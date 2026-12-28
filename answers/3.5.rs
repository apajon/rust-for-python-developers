pub fn pair(xs: &mut [u32], i: usize, j: usize) -> Option<(&mut u32, &mut u32)> {
    if i >= j || j >= xs.len() {
        return None;
    }
    let (left, right) = xs.split_at_mut(j);
    Some((&mut left[i], &mut right[0]))
}
pub fn transfer(xs: &mut [u32], i: usize, j: usize) -> bool {
    let Some((a, b)) = pair(xs, i, j) else {
        return false;
    };
    if *a == 0 || *b == u32::MAX {
        return false;
    }
    *a -= 1;
    *b += 1;
    true
}
