pub fn apply_ptr(f: fn(i32) -> i32, x: i32) -> i32 {
    f(x)
}
pub fn apply<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 {
    f(x)
}
pub fn transform<F: Fn(i32) -> i32>(xs: &[i32], f: F) -> Vec<i32> {
    xs.iter().copied().map(f).collect()
}
