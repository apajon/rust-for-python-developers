use std::collections::HashMap;
type Map=HashMap<String,f64>;
fn find<'a>(m:&'a Map,k:&str)->Option<&'a f64> {
    m.get(k)
}
fn require<'a>(m:&'a Map,k:&str)->Result<&'a f64,&'static str> {
    find(m,k).ok_or("clé absente")
}
fn positive(x:i32)->Result<u32,&'static str> {
    match u32::try_from(x) {
        Ok(0)=>Err("zéro"),
        Ok(n)=>Ok(n),
        Err(_)=>Err("négatif"),
    }
}
