fn main() {
    let a=Trace("a");
    {
        let b=Trace("b");
        let c=b;
        drop(c);
        println!("marqueur");
    }
    println!("encore {}",a.0);
}
