fn main() {
    let view;
    {
        let v = vec![1, 2];
        view = &v[0];
    }
    println!("{view}");
}
