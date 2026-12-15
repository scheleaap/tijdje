//! The ports through which the App reaches the outside world. The App owns
//! them; adapters outside the App implement them.

mod clipboard;
mod clock;
mod moco;

pub use clipboard::{Clipboard, NoClipboard};
pub use clock::Clock;
pub use moco::{Moco, MocoError, RequestId};
