struct Ticket<'a>(&'a str);
impl Drop for Ticket<'_> {
    fn drop(&mut self) { println!("release {}", self.0); }
}
fn acquire(ok: bool) -> Result<(), &'static str> {
    let _a = Ticket("A");
    {
        let _b = Ticket("B");
        let status = if ok { Ok(()) } else { Err("offline") };
        status?;
        println!("ready");
    }
    println!("done");
    Ok(())
}
fn main() {
    assert_eq!(acquire(false), Err("offline"));
    assert_eq!(acquire(true), Ok(()));
}
