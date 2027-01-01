fn consume(mut name:String)->String {
    name.insert_str(0,"sensor/");
    name
}
fn main() {
    let a=String::from("X");
    let b=a;
    let full=consume(b);
    println!("{full}");
    let id=12u32;
    let copy=id;
    assert_eq!(id,copy);
}
