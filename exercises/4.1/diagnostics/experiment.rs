fn main() {
    fn same<const N: usize>(_: &[f64; N], _: &[f64; N]) {}
    same(&[1., 2.], &[1., 2., 3.]);
}
