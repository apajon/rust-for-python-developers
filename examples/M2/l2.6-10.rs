let mut data = Vec::<i32>::with_capacity(2);
println!("len={} capacity={}", data.len(), data.capacity());
for v in 1..=6 {
    data.push(v);
    println!("len={} capacity={}", data.len(), data.capacity());
}
let middle = &mut data[1..4];
for x in middle.iter_mut() {
    *x *= 10;
}
println!("{data:?}");
