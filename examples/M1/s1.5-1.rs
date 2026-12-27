fn polar((x,y):(f64,f64))->(f64,f64) {
    (x.hypot(y), y.atan2(x))
}
fn dot_3d(a:[f64;3],b:[f64;3])->f64 {
    let mut s=0.0;
    for i in 0..a.len() { s+=a[i]*b[i]; }
    s
}
fn clamp_joints(p:[f64;6],lo:[f64;6],hi:[f64;6])->[f64;6] {
    let mut out=[0.0;6];
    for i in 0..p.len() { out[i]=clamp(p[i],lo[i],hi[i]); }
    out
}
fn mat_vec_3d(m:[[f64;3];3],v:[f64;3])->[f64;3] {
    let mut out=[0.0;3];
    for i in 0..out.len() { out[i]=dot_3d(m[i],v); }
    out
}
