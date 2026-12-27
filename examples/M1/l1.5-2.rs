fn project(m: [[f64; 3]; 2], v: [f64; 3]) -> [f64; 2] {
    let mut out = [0.0; 2];
    for row in 0..2 {
        for col in 0..3 {
            out[row] += m[row][col] * v[col];
        }
    }
    out
}
