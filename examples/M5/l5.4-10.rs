fn revise(value: &mut i32, version: &mut u8, next: i32)
    -> Result<(), &'static str>
{
    if *value == next { return Ok(()); }
    *value = next;
    *version = version.checked_add(1).ok_or("full")?;
    Ok(())
}
fn main() {
    let (mut value, mut version) = (7, u8::MAX);
    let status = revise(&mut value, &mut version, 9);
    println!("{status:?} {value} {version}");
}
