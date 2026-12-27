fn estimate(names: &Vec<String>) -> usize {
    let slots = names.capacity() * size_of::<String>();
    let bytes = names.iter().map(String::capacity).sum::<usize>();
    size_of::<Vec<String>>() + slots + bytes
}
use std::mem::size_of;
fn main() {
    let mut names = Vec::with_capacity(3);
    let start = estimate(&names);
    names.push(String::from("x"));
    names.push(String::from("épaule"));
    let first = names[0].capacity();
    assert_eq!(estimate(&names), start + first + names[1].capacity());
    let last = names.pop().unwrap();
    assert_eq!(estimate(&names), start + first);
    assert_eq!(last, "épaule");
}
