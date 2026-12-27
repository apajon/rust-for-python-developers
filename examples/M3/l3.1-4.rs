fn main() {
    let mut buffer = String::with_capacity(8);
    buffer.push_str("écho");
    let bytes = buffer.len();
    let reserved = buffer.capacity();
    let header = std::mem::size_of_val(&buffer);
    buffer.clear();
    println!("{bytes} {reserved} {header}");
    println!("{} {}", buffer.len(), buffer.capacity());
    assert_eq!(buffer.capacity(), reserved);
}
