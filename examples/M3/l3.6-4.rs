let long = String::from("base");
let chosen;
{
    let short = String::from("outil");
    chosen = select(&long, &short, true);
}
println!("{chosen}");
