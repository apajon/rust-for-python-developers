// tests/public.rs
use state_core::{Data,Failure,insert,update};
#[test]
fn contract() {
    let mut d=Data::new();
    insert(&mut d,7,2.).unwrap();
    assert_eq!(insert(&mut d,7,3.),Err(Failure::Duplicate(7)));
    assert_eq!(d.get(&7),Some(&2.));
    assert_eq!(update(&mut d,5,1.),Err(Failure::Missing(5)));
    assert_eq!(d.get(&5), None);
    assert_eq!(d.get(&7), Some(&2.0));
    assert_eq!(update(&mut d,5,f64::NAN),Err(Failure::NonFinite));
}
