fn clean(s:&str)->&str { s.trim() }
fn main() {
    let label=String::from("Aé");
    assert_eq!((label.len(),label.chars().count()),(3,2));
    assert_eq!(label.get(0..2),None);
    assert_eq!(clean("  axe  "),"axe");
    let id=format!("capteur/{}",clean(&label));
    println!("{id}");
}
