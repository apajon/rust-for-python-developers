fn add_pair(d: &mut Data, a: (u32, f64), b: (u32, f64))
    -> Result<(), Failure>
{
    let x = finite(a.1)?;
    let y = finite(b.1)?;
    if d.contains_key(&a.0) { return Err(Failure::Duplicate(a.0)); }
    if a.0 == b.0 || d.contains_key(&b.0) {
        return Err(Failure::Duplicate(b.0));
    }
    d.insert(a.0, x);
    d.insert(b.0, y);
    Ok(())
}
#[test]
fn both_or_neither() {
    let mut d = Data::from([(12, 2.)]);
    let before = d.clone();
    assert_eq!(add_pair(&mut d, (9, 1.), (12, 3.)), Err(Failure::Duplicate(12)));
    assert_eq!(d, before);
    assert_eq!(add_pair(&mut d, (9, 1.), (9, 3.)), Err(Failure::Duplicate(9)));
    assert_eq!(d, before);
    assert_eq!(add_pair(&mut d, (12, 1.), (9, f64::NAN)), Err(Failure::NonFinite));
    assert_eq!(d, before);
    assert_eq!(add_pair(&mut d, (9, 1.), (8, 3.)), Ok(()));
    assert_eq!(d, Data::from([(12, 2.), (9, 1.), (8, 3.)]));
}
