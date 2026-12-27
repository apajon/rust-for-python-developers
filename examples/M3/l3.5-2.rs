fn adjust(q: &mut [f64], i: usize, j: usize) {
    assert!(i < j && j < q.len());
    let a = &mut q[i];
    let b = &mut q[j]; // E0499 attendu
    *a += 1.0;
    *b -= 1.0;
}
