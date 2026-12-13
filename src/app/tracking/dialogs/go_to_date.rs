//! The "Go to date" dialog: an input field for a date and the buttons Go,
//! Today and Cancel.

use jiff::civil::Date;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::{
    app::{
        active_input::ActiveInput,
        dialog::Dialog,
        field_clipboard::FieldClipboard,
        keys::{Modifiers, one_line},
    },
    domain::calendar,
};

/// The date formats the input field takes, as shown to the user.
const DATE_FORMATS: &str = "YYYY-MM-DD, DD MMM or DD MMM YYYY";

/// A button of the dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoToDateButton {
    Go,
    Today,
    Cancel,
}

/// What the Tracking screen must do after a key in the dialog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GoToDateOutcome {
    /// Keep the dialog open and show this notification.
    Notify(String),
    /// Close the dialog without going anywhere.
    Cancel,
    /// Close the dialog and go to this day.
    GoTo(Date),
}

fn invalid_date_message(text: &str) -> String {
    if text.is_empty() {
        format!("Type a date ({DATE_FORMATS})")
    } else {
        format!("{text} is not a valid date ({DATE_FORMATS})")
    }
}

/// The dialog's state: the typed date, and whether the input field or one of
/// the buttons has focus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoToDate {
    /// The title, the label above the input field and the buttons; its
    /// selected button is the focused one while the input field hasn't focus.
    pub dialog: Dialog<GoToDateButton>,
    /// The typed date.
    pub input: ActiveInput,
    /// Whether the input field has focus rather than a button.
    pub input_focused: bool,
}

impl GoToDate {
    /// The dialog as it opens: an empty input field with focus.
    pub fn new() -> Self {
        Self {
            dialog: Dialog {
                title: "Go to date",
                message: format!("Date ({DATE_FORMATS}):"),
                buttons: vec![
                    ("Go", GoToDateButton::Go),
                    ("Today", GoToDateButton::Today),
                    ("Cancel", GoToDateButton::Cancel),
                ],
                selected: 0,
            },
            input: ActiveInput::with_text(""),
            input_focused: true,
        }
    }

    /// Handles a key while the dialog is open. Ctrl+C/Ctrl+V copy and paste
    /// the input field's text while it has focus, as in other input fields;
    /// the dialog itself handles all other keys. Returns what the Tracking screen must do,
    /// if anything.
    pub fn handle_key(
        &mut self,
        key: KeyEvent,
        clipboard: &mut FieldClipboard,
        today: Date,
    ) -> Option<GoToDateOutcome> {
        match (key.code, Modifiers::of(key)) {
            (KeyCode::Char('c'), Modifiers::Ctrl) => self.copy(clipboard),
            (KeyCode::Char('v'), Modifiers::Ctrl) => self.paste(clipboard),
            _ => self
                .handle_dialog_key(key)
                .map(|button| self.press(button, today)),
        }
    }

    /// Copies the typed date (Ctrl+C).
    fn copy(&self, clipboard: &mut FieldClipboard) -> Option<GoToDateOutcome> {
        if !self.input_focused {
            return None;
        }
        let copied = clipboard.copy(&self.input.text());
        copied
            .err()
            .map(|message| GoToDateOutcome::Notify(message.to_owned()))
    }

    /// Replaces the typed date with the clipboard text, on one line (Ctrl+V).
    /// It doesn't go to the date yet.
    fn paste(&mut self, clipboard: &mut FieldClipboard) -> Option<GoToDateOutcome> {
        if !self.input_focused {
            return None;
        }
        match clipboard.trimmed_text() {
            Ok(text) => {
                self.input = ActiveInput::with_text(&one_line(&text));
                None
            }
            Err(message) => Some(GoToDateOutcome::Notify(message.to_owned())),
        }
    }

    /// Returns what pressing `button` means. A typed date on a weekend, like today on
    /// a weekend, means the Friday before. An invalid date keeps the dialog
    /// open, with a notification, so it can be fixed.
    fn press(&self, button: GoToDateButton, today: Date) -> GoToDateOutcome {
        let date = match button {
            GoToDateButton::Go => {
                let text = self.input.text();
                match calendar::parse_date(&text, today) {
                    Some(date) => date,
                    None => return GoToDateOutcome::Notify(invalid_date_message(text.trim())),
                }
            }
            GoToDateButton::Today => today,
            GoToDateButton::Cancel => return GoToDateOutcome::Cancel,
        };
        GoToDateOutcome::GoTo(calendar::weekday_on_or_before(date))
    }

    /// Handles keys for the dialog itself, as in Midnight Commander's dialogs:
    /// Tab/Shift+Tab move focus between the input field and the buttons;
    /// typing goes to the focused input field; Alt and a button's first
    /// letter choose that button, and so does the plain letter while a button
    /// has focus; ←/→ move between buttons; Enter presses the focused button,
    /// or Go in the input field; Esc cancels. Returns the chosen button, if
    /// any.
    fn handle_dialog_key(&mut self, key: KeyEvent) -> Option<GoToDateButton> {
        let modifiers = Modifiers::of(key);
        match (key.code, modifiers) {
            (KeyCode::Esc, _) => Some(GoToDateButton::Cancel),
            (KeyCode::Tab, Modifiers::None) => self.move_focus(1),
            (KeyCode::BackTab, Modifiers::None) => self.move_focus(self.dialog.button_count()),
            (KeyCode::Char(c), Modifiers::Alt)
                if !key.modifiers.contains(KeyModifiers::CONTROL) =>
            {
                self.dialog.use_hotkey(c)
            }
            _ if self.input_focused => self.handle_input_key(key, modifiers),
            (code, Modifiers::None) => self.handle_button_key(code),
            _ => None,
        }
    }

    /// Keys while the input field has focus: Enter means Go, other keys edit
    /// the date. Ctrl with a letter types nothing.
    fn handle_input_key(&mut self, key: KeyEvent, modifiers: Modifiers) -> Option<GoToDateButton> {
        match (key.code, modifiers) {
            (KeyCode::Enter, Modifiers::None) => Some(GoToDateButton::Go),
            (KeyCode::Char(c), Modifiers::None) => {
                self.input.insert(c);
                None
            }
            _ => {
                self.input.apply_editing_key(key);
                None
            }
        }
    }

    /// Keys without modifiers while a button has focus.
    fn handle_button_key(&mut self, code: KeyCode) -> Option<GoToDateButton> {
        match code {
            KeyCode::Left => {
                self.dialog.select_previous();
                None
            }
            KeyCode::Right => {
                self.dialog.select_next();
                None
            }
            KeyCode::Enter => Some(self.dialog.selected_action()),
            KeyCode::Char(c) => self.dialog.use_hotkey(c),
            _ => None,
        }
    }

    /// Moves focus `steps` places forward through the input field and the
    /// buttons, wrapping around. Never chooses a button.
    fn move_focus(&mut self, steps: usize) -> Option<GoToDateButton> {
        let places = self.dialog.button_count() + 1;
        let current = if self.input_focused {
            0
        } else {
            self.dialog.selected_index() + 1
        };
        let next = (current + steps) % places;
        self.input_focused = next == 0;
        self.dialog.select(next.saturating_sub(1));
        None
    }

    /// The selected button as shown: none while the input field has focus.
    pub fn shown_selected_button(&self) -> Option<usize> {
        (!self.input_focused).then_some(self.dialog.selected_index())
    }
}
