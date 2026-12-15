//! The ports through which the App reaches the outside world. The App owns
//! them; adapters outside the App implement them.

mod moco;

pub use moco::{Moco, MocoError, RequestId};
