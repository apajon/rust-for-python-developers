mod error;
mod registry;
pub use error::Failure;
#[cfg(feature = "diagnostics")]
pub use registry::count;
pub use registry::{Data, insert, update};
