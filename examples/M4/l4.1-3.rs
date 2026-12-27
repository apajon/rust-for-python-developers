let a = Frame { samples: [true, false] };
let b: Frame<String, 0> = Frame { samples: [] };
println!("{:?} {:?}", a.first(), b.first());
