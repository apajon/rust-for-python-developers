use std::collections::HashMap;
let mut data = HashMap::from([(12, 1.0)]);
let duplicate = data.insert(12, 9.0).is_some();
println!("doublon = {duplicate}");
println!("après = {:?}", data.get(&12));
