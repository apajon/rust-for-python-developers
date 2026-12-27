fn square(x:f64)->f64 { x*x }
fn norm_2d(x:f64,y:f64)->f64 { (square(x)+square(y)).sqrt() }
fn distance_2d(a:f64,b:f64,c:f64,d:f64)->f64 {
    norm_2d(c-a,d-b)
}
fn calibrated_position(raw:i16, offset:i16)->f64 {
    let mm = {
        let x = i32::from(raw);
        x + i32::from(offset)
    };
    f64::from(mm) / 1000.0
}
