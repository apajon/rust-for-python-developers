fn first<'a>(name:&'a str,prefix:&str)->&'a str {
    println!("{}", name.starts_with(prefix));
    name
}
fn owned()->String { String::from("arm/1") }
fn main() {
    let name=owned();
    let result;
    {
        let prefix=String::from("arm");
        result=first(&name,&prefix);
    }
    println!("{result}");
}
