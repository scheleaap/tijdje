//! What a screen shares with `App`: the context it works in and what it asks
//! `App` to do after a key.

use jiff::civil::Date;

use super::{field_clipboard::FieldClipboard, keys::GlobalKey, session::Session};

/// The part of `App`'s state that a screen may use while handling a key.
pub(super) struct ScreenContext<'a> {
    pub session: &'a mut Session,
    pub clipboard: &'a mut FieldClipboard,
    pub today: Date,
    pub notification: &'a mut Notification,
}

/// The global notification: a one-line message centered over the screen,
/// shown until the next key press.
#[derive(Debug, Default)]
pub(super) struct Notification(Option<String>);

impl Notification {
    /// Shows `text` until the next key press.
    pub fn show(&mut self, text: impl Into<String>) {
        self.0 = Some(text.into());
    }

    /// Hides the notification, if one is shown.
    pub fn clear(&mut self) {
        self.0 = None;
    }

    /// Returns the text shown, if any.
    pub fn text(&self) -> Option<&str> {
        self.0.as_deref()
    }
}

/// What a screen asks `App` to do after a key.
#[derive(Debug)]
pub(super) enum ScreenOutcome {
    Continue,
    /// Carry out this key, which works on every screen.
    Global(GlobalKey),
}
