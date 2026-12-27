use std::collections::hash_map::Entry;
fn insert(d:&mut Data,k:u32,x:f64)->Result<(),Failure> {
    let x=finite(x)?;
    match d.entry(k) {
        Entry::Occupied(_)=>Err(Failure::Duplicate(k)),
        Entry::Vacant(e)=>{ e.insert(x); Ok(()) }
    }
}
fn update(d:&mut Data,k:u32,x:f64)->Result<(),Failure> {
    let x=finite(x)?;
    let slot=d.get_mut(&k).ok_or(Failure::Missing(k))?;
    *slot=x;
    Ok(())
}
#[test]
fn preserve() {
    let mut d=Data::new();
    assert_eq!(insert(&mut d,12,0.),Ok(()));
    assert_eq!(insert(&mut d,12,5.),Err(Failure::Duplicate(12)));
    assert_eq!(d.get(&12),Some(&0.));
    update(&mut d,12,2.).unwrap();
    assert_eq!(update(&mut d,12,f64::NAN),Err(Failure::NonFinite));
    assert_eq!(d.get(&12),Some(&2.));
    assert_eq!(update(&mut d,9,f64::INFINITY),Err(Failure::NonFinite));
}
