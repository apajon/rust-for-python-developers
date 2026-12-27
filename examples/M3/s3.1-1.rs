use std::mem::size_of;
fn main() {
    println!("{}",size_of::<String>());
    println!("{}",size_of::<Vec<f64>>());
    println!("{}",size_of::<[f64;6]>());
    println!("{}",size_of::<Box<[f64;6]>>());
    {
        let mut v=Vec::with_capacity(2);
        v.extend(0..100);
        println!("{} {}",v.len(),v.capacity());
    }
}
