use std::collections::HashMap;
fn main() {
    let mut map=HashMap::<String,f64>::new();
    assert_eq!(map.insert("x".into(),0.),None);
    assert_eq!(map.insert("x".into(),3.),Some(0.));
    if let Some(x)=map.get_mut("x") { *x += 1.; }
    assert_eq!(map.get("x"),Some(&4.));
    assert_eq!(map.get("y"),None);
}
