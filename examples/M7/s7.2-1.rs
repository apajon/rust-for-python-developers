fn twice<F:FnMut()>(mut f:F) { f(); f(); }
fn once<F:FnOnce()->String>(f:F)->String { f() }
fn main() {
    let mut count=0;
    twice(|| count+=1);
    assert_eq!(count,2);
    let label=String::from("axe");
    let take=move || label;
    assert_eq!(once(take),"axe");
}
