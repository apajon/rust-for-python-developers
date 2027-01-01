use std::fmt;
impl fmt::Display for Failure {
    fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result {
        match self {
            Self::Missing(i)=>write!(f,"missing key {i}"),
            Self::Duplicate(i)=>write!(f,"duplicate key {i}"),
            Self::NonFinite=>write!(f,"nonfinite value"),
        }
    }
}
impl std::error::Error for Failure {}
fn finite(x:f64)->Result<f64,Failure> {
    if x.is_finite() { Ok(x) } else { Err(Failure::NonFinite) }
}
#[test]
#[should_panic(expected="invariant")]
fn intentional() { panic!("invariant"); }
