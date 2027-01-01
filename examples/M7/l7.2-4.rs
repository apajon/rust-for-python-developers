fn main() {
    let mut n = 0;
    let mut tick = || {
        n += 1;
        n
    };
    println!("{} {}", tick(), tick());
    println!("outside={n}");
}
