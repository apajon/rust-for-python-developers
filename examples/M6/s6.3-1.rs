// src/lib.rs
#[cfg(feature="diagnostics")]
pub fn count(d:&Data)->usize { d.len() }

// Dans une fonction de l’exemple
// #[cfg(feature="diagnostics")]
// println!("{}",state_core::count(&d));
