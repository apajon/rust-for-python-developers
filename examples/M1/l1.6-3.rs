let limit = 10;
let x = 4;
let message = match x {
    n if n == limit => "limite",
    n => { println!("mesure {n}"); "autre" }
};
println!("{message}");
