fn read_at(xs:&[f64],raw:&str)->Result<f64,&'static str> {
    let i=index(raw)?;
    let x=*xs.get(i).ok_or("hors limites")?;
    if !x.is_finite() { return Err("non fini"); }
    Ok(x)
}
fn main() {
    let a=[2.,f64::NAN];
    assert_eq!(read_at(&a,"0"),Ok(2.));
    assert_eq!(read_at(&a,"-1"),Err("indice"));
    assert_eq!(read_at(&a,"9"),Err("hors limites"));
    assert_eq!(read_at(&a,"1"),Err("non fini"));
}
