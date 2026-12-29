let mut q = [0.0; 3];
q[1] = 0.5;
for angle in q { println!("{angle}"); }
for angle in &q { println!("{angle}"); }
println!("{:?}", q.get(q.len()));
