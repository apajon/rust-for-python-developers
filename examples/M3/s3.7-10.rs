struct Lease(&'static str);
impl Drop for Lease {
    fn drop(&mut self) { println!("end {}", self.0); }
}

fn process(cancel: bool) {
    let _a = Lease("A");
    {
        let b = Lease("B");
        if cancel { return; }
        drop(b);
        println!("saved");
    }
    println!("done");
}

fn main() {
    process(true);
    println!("---");
    process(false);
}
