fn changed<T>(old: &T, next: &T) -> bool {
    old != next
}
fn main() {
    println!("{}", changed(&2, &3));
}
