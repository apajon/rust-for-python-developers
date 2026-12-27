fn apply<F:Fn(i32)->i32>(f:F,x:i32)->i32 { f(x) }
fn square(x:i32)->i32 { x*x }
fn main() {
    let gain=3;
    assert_eq!(apply(|x| x*gain,4),12);
    assert_eq!(apply(square,4),16);
}
