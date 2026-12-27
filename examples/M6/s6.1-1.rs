// src/lib.rs
mod error;
mod registry;
pub use error::Failure;
pub use registry::{Data,insert,update};

// Dans registry.rs, avant les définitions de 5.4
// use crate::error::{Failure,finite};
// Rendre Data, insert et update publics.
// Dans error.rs, pub enum Failure et pub(crate) fn finite.

// examples/read.rs
// use state_core::{Data,insert};
// fn main() {
//     let mut d=Data::new();
//     insert(&mut d,1,2.).unwrap();
//     println!("{:?}",d.get(&1));
// }
