//! The system clipboard, the production [`Clipboard`].

use crate::app::ports::Clipboard;

/// The desktop clipboard (X11 or Wayland), via arboard.
pub struct SystemClipboard(Option<arboard::Clipboard>);

impl SystemClipboard {
    /// Connects to the clipboard; without one, copying and pasting do nothing.
    pub fn new() -> Self {
        Self(arboard::Clipboard::new().ok())
    }
}

impl Default for SystemClipboard {
    fn default() -> Self {
        Self::new()
    }
}

impl Clipboard for SystemClipboard {
    fn get_text(&mut self) -> Option<String> {
        match self.0.as_mut()?.get_text() {
            Ok(text) => Some(text),
            // Empty, or holding something other than text.
            Err(arboard::Error::ContentNotAvailable) => Some(String::new()),
            Err(_) => None,
        }
    }

    fn set_text(&mut self, text: &str) -> bool {
        self.0
            .as_mut()
            .is_some_and(|clipboard| clipboard.set_text(text).is_ok())
    }
}
