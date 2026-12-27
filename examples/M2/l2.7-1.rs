use std::collections::HashMap;
let mut counts = HashMap::new();
for id in [12u32,7,12] {
    *counts.entry(id).or_insert(0u64) += 1;
}
