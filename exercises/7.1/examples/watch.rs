use signals::transform;
fn main() {
    let limit = 3;
    let flags = transform(&[4, 4, 0], |x| i32::from(x > limit));
    println!("{flags:?}");
}
