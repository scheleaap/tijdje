//! Copying and pasting a field's text, on top of the system clipboard port.

use super::{Field, Focus, tracking::field_editor::invalid_time_message};
use crate::clipboard::{Clipboard, NoClipboard};

const NO_CLIPBOARD: &str = "The clipboard is not available";
const EMPTY_CLIPBOARD: &str = "The clipboard is empty";

/// The clipboard as the input fields use it: each operation returns the
/// notification to show when it can't be done.
pub struct FieldClipboard(Box<dyn Clipboard>);

impl FieldClipboard {
    /// Creates the clipboard without a system clipboard: copying and pasting only notify.
    pub fn new() -> Self {
        Self(Box::new(NoClipboard))
    }

    /// Uses `clipboard` from now on.
    pub fn set(&mut self, clipboard: Box<dyn Clipboard>) {
        self.0 = clipboard;
    }

    /// Puts `text` on the clipboard (Ctrl+C).
    pub fn copy(&mut self, text: &str) -> Result<(), &'static str> {
        if self.0.set_text(text) {
            Ok(())
        } else {
            Err(NO_CLIPBOARD)
        }
    }

    /// Returns the clipboard's text, trimmed, or the notification to show instead
    /// when the clipboard isn't available or is empty.
    pub fn trimmed_text(&mut self) -> Result<String, &'static str> {
        match self.0.get_text().map(|text| text.trim().to_owned()) {
            None => Err(NO_CLIPBOARD),
            Some(text) if text.is_empty() => Err(EMPTY_CLIPBOARD),
            Some(text) => Ok(text),
        }
    }

    /// Returns the value the clipboard text gives the input field at `focus` (Ctrl+V).
    /// A time may be pasted as `HHMM`, `HH:MM` or `H:MM`; anything else is
    /// rejected with a notification.
    pub fn paste_into(&mut self, focus: Focus) -> Result<String, String> {
        let Some(clipboard_text) = self.0.get_text() else {
            return Err(NO_CLIPBOARD.to_owned());
        };
        let text = clipboard_text.trim();
        // Only spaces paste as no day note or project, as when typed; other
        // fields take them for an empty clipboard.
        let clears_with_spaces = focus == Focus::DayNote || focus.field() == Some(Field::Project);
        if clipboard_text.is_empty() || (text.is_empty() && !clears_with_spaces) {
            return Err(EMPTY_CLIPBOARD.to_owned());
        }
        focus
            .pasted_value(text)
            .ok_or_else(|| invalid_time_message(text))
    }
}
