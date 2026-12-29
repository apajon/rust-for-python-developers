fn add(a: u8, b: u8) -> u8 {
    a + b
}
fn main() {
    let (a, b) = (250_u8, 10_u8);
    println!("checked     {:?}", a.checked_add(b));
    println!("wrapping    {}", a.wrapping_add(b));
    println!("saturating  {}", a.saturating_add(b));
    println!("overflowing {:?}", a.overflowing_add(b));
    println!("ordinary    {}", add(a, b));
}
