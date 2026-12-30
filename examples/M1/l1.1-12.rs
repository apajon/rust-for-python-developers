let mut position = 10.0;
{
    let position = position + 2.5;
    println!("inside = {position}");
}
position += 1.0;
println!("outside = {position}");
