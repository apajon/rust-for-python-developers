fn increment(x: &mut i32) { *x += 1; }
let mut n = 0;
let r = &mut n;
increment(r);
increment(r);
println!("{r}");
