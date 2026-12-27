fn length(points: &[(f64,f64)]) -> f64 {
    let mut prev: Option<(f64,f64)> = None;
    let mut d=0.0;
    for &(x,y) in points {
        if let Some((a,b))=prev {
            d += (x-a).hypot(y-b);
        }
        prev=Some((x,y));
    }
    d
}
fn main() {
    assert_eq!(length(&[(3.,4.),(6.,8.)]),5.);
    assert_eq!(length(&[]),0.);
}
