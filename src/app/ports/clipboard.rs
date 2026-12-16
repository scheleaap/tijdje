//! The port to the system clipboard, so tests can use a fake one.

/// Holds text that Ctrl+C copies and Ctrl+V pastes.
pub trait Clipboard {
    /// Returns the clipboard's text, if there is any.
    fn get_text(&mut self) -> Option<String>;
    /// Puts `text` on the clipboard; returns whether that worked.
    fn set_text(&mut self, text: &str) -> bool;
}

/// No clipboard: copying and pasting do nothing.
pub struct NoClipboard;

impl Clipboard for NoClipboard {
    fn get_text(&mut self) -> Option<String> {
        None
    }

    fn set_text(&mut self, _text: &str) -> bool {
        false
    }
}
