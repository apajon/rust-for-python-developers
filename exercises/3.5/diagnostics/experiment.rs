fn main() {
    let mut v = [2, 5, 9];
    let a = &mut v[0];
    let b = &mut v[2];
    *a -= 1;
    *b += 1;
}
