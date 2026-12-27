let temperature = 20_i16;
{
    let temperature = f64::from(temperature) + 0.25;
    println!("corrigée = {temperature}");
}
println!("brute = {temperature}");
