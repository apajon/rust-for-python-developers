fn next(text: &str) -> Result<u32, std::num::ParseIntError> {
    println!("parse");
    let n = text.parse::<u16>()?;
    println!("increment");
    Ok(u32::from(n) + 1)
}
fn main() {
    for s in ["2", "x", "65535"] {
        println!("{:?}", next(s));
    }
}
