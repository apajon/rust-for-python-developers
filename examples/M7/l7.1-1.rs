fn apply(f:fn(i32)->i32,x:i32)->i32 { f(x) }
fn main() {
    assert_eq!(apply(|x| x+1,4),5);
}
