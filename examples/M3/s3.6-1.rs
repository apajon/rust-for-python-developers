fn first<'a>(name:&'a str,prefix:&str)->&'a str {
    println!("{prefix}");
    name
}
fn owned()->String { String::from("axe") }
fn main() {
    let name=owned();
    let result;
    {
        let prefix=String::from("test");
        result=first(&name,&prefix);
    }
    println!("{result}");
}
