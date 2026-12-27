let mut q = [10, 20, 30, 40];
let (left, right) = q.split_at_mut(2);
left[1] += right[0];
right[0] = 0;
println!("{q:?}");
