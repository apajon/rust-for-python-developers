use std::mem::size_of_val;

fn main() {
    let mut batch = Vec::<String>::with_capacity(2);
    let mut tag = String::with_capacity(32);
    tag.push_str("imu");
    println!("A {} {}", tag.len(), tag.capacity());
    batch.push(tag);
    println!("B {} {}", batch.len(), batch.capacity());
    println!("C {}", size_of_val(batch.as_slice()));
    batch.clear();
    println!("D {} {}", batch.len(), batch.capacity());
}
