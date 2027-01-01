fn read_at(xs:&[f64],raw:&str)->Result<f64,&'static str> {
    let i=index(raw)?;
    let x=*xs.get(i).ok_or("bounds")?;
    if !x.is_finite() { return Err("nonfinite"); }
    Ok(x)
}
fn main() {
    let a=[2.,f64::NAN];
    assert_eq!(read_at(&a,"0"),Ok(2.));
    assert_eq!(read_at(&a,"-1"),Err("index"));
    assert_eq!(read_at(&a,"9"),Err("bounds"));
    assert_eq!(read_at(&a,"1"),Err("nonfinite"));
}
