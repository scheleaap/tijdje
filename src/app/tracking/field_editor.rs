//! Field editor: owns the active input of the focused field, from starting
//! to edit to accepting or rejecting it. Returns what happened; `App`
//! writes an accepted value into the day and moves focus.

use ratatui::crossterm::event::{KeyCode, KeyEvent};

use super::field_values;
use crate::app::{
    Field, Focus, active_input::ActiveInput, field_clipboard::FieldClipboard, focus::Direction,
    keys::Modifiers,
};
use crate::domain::{Day, TimeOfDay, Timesheet};

/// Returns the notification for `text`, which isn't a valid time.
pub(in crate::app) fn invalid_time_message(text: &str) -> String {
    format!("{text} is not a valid time (HHMM, 0000–2359)")
}

/// What a key does while editing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EditingAction {
    /// Esc: rejects the active input.
    Reject,
    /// Accepts the active input, first taking the project suggestion if
    /// `takes_suggestion`, then moves focus `then`.
    Accept {
        takes_suggestion: bool,
        then: AfterAccepting,
    },
    /// →: takes the project suggestion, or else moves the cursor.
    TakeSuggestionOrEdit,
    /// Types, moves the cursor or deletes; other keys do nothing.
    Edit,
}

impl EditingAction {
    fn of(key: KeyEvent) -> Self {
        let modifiers = Modifiers::of(key);
        let plain = modifiers == Modifiers::None;
        let accept = |then| EditingAction::Accept {
            takes_suggestion: then != AfterAccepting::Stay,
            then,
        };
        match key.code {
            KeyCode::Esc => EditingAction::Reject,
            KeyCode::Enter if plain => accept(AfterAccepting::Stay),
            KeyCode::Enter if modifiers == Modifiers::Ctrl => accept(AfterAccepting::Down),
            KeyCode::Enter if modifiers == Modifiers::CtrlShift => accept(AfterAccepting::Up),
            KeyCode::Tab if plain => accept(AfterAccepting::Field(Direction::Forward)),
            KeyCode::BackTab if plain => accept(AfterAccepting::Field(Direction::Backward)),
            // Unlike Modifiers, Shift counts here: Shift+→ only moves the cursor.
            KeyCode::Right if key.modifiers.is_empty() => EditingAction::TakeSuggestionOrEdit,
            _ => EditingAction::Edit,
        }
    }
}

/// Where focus goes after accepting the active input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum AfterAccepting {
    /// Enter: stays on the field.
    Stay,
    /// Tab/Shift+Tab: the next/previous field.
    Field(Direction),
    /// Ctrl+Enter: the field below, or a new period after the last one.
    Down,
    /// Ctrl+Shift+Enter: the field above.
    Up,
}

/// An accepted value, parsed for the focused field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum FieldValue {
    /// The day note, Project or Notes.
    Text(String),
    /// From or To; `None` when emptied.
    Time(Option<TimeOfDay>),
}

/// What the editor did with a key or a request to accept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum EditorOutcome {
    /// Still editing, or nothing happened.
    Editing,
    /// The active input was rejected, or there was none to accept.
    Rejected,
    /// The active input was accepted and is gone; focus moves `then`.
    Accepted {
        value: FieldValue,
        then: AfterAccepting,
    },
    /// The active input isn't a valid time; it stays, and the message is to
    /// be shown.
    Invalid(String),
}

/// The focused field is being edited while it holds an active input.
#[derive(Debug, Default)]
pub(super) struct FieldEditor {
    input: Option<ActiveInput>,
}

impl FieldEditor {
    /// Returns whether a field is being edited.
    pub(super) fn is_editing(&self) -> bool {
        self.input.is_some()
    }

    /// Returns the active input, for drawing it.
    pub(super) fn input_mut(&mut self) -> Option<&mut ActiveInput> {
        self.input.as_mut()
    }

    /// Copies (Ctrl+C) the active input while editing, or else the value of
    /// the field at `focus` in `day`. Checkboxes can't be copied. Returns the
    /// notification to show when it can't be done.
    pub(super) fn copy(
        &self,
        clipboard: &mut FieldClipboard,
        focus: Focus,
        day: &Day,
    ) -> Result<(), &'static str> {
        if !focus.takes_text() {
            return Ok(());
        }
        let text = match &self.input {
            Some(input) => input.text(),
            None => field_values::text(day, focus),
        };
        clipboard.copy(&text)
    }

    /// Accepts (Ctrl+V) the clipboard text as input for the field at `focus`,
    /// replacing any active input (see `accept_text`). Does nothing on
    /// checkboxes. Returns the notification to show when the clipboard can't
    /// be pasted.
    pub(super) fn paste(
        &mut self,
        clipboard: &mut FieldClipboard,
        focus: Focus,
    ) -> Result<EditorOutcome, String> {
        if !focus.takes_text() {
            return Ok(EditorOutcome::Editing);
        }
        let value = clipboard.paste_into(focus)?;
        Ok(self.accept_text(focus, &value))
    }

    /// Starts editing (Enter) with the field's `current` value.
    pub(super) fn start_with(&mut self, current: &str) {
        self.input = Some(ActiveInput::with_text(current));
    }

    /// Starts editing the input field at `focus` by typing `c`: active input
    /// with `c` replaces its value, if the field takes `c`.
    pub(super) fn start_typing(&mut self, focus: Focus, c: char) {
        if !focus.accepts(c, 0) {
            return;
        }
        let mut input = ActiveInput::with_text("");
        input.insert(c);
        self.input = Some(input);
    }

    /// Handles a key while editing: only editing keys work; Enter, Tab/Shift+Tab,
    /// Ctrl+Enter and Ctrl+Shift+Enter accept, Esc rejects. → at the end of
    /// the input takes the project suggestion and keeps editing;
    /// Tab/Shift+Tab, Ctrl+Enter and Ctrl+Shift+Enter take it before
    /// accepting. Other keys are ignored silently.
    pub(super) fn handle_key(
        &mut self,
        key: KeyEvent,
        focus: Focus,
        timesheet: &Timesheet,
    ) -> EditorOutcome {
        match EditingAction::of(key) {
            EditingAction::Reject => {
                self.input = None;
                EditorOutcome::Rejected
            }
            EditingAction::Accept {
                takes_suggestion,
                then,
            } => {
                if takes_suggestion {
                    self.take_project_suggestion(focus, timesheet);
                }
                match self.accept(focus) {
                    EditorOutcome::Accepted { value, .. } => {
                        EditorOutcome::Accepted { value, then }
                    }
                    other => other,
                }
            }
            EditingAction::TakeSuggestionOrEdit => {
                if !self.take_project_suggestion(focus, timesheet) {
                    self.edit(key, focus);
                }
                EditorOutcome::Editing
            }
            EditingAction::Edit => {
                self.edit(key, focus);
                EditorOutcome::Editing
            }
        }
    }

    /// Accepts the active input for the field at `focus`, staying there. An
    /// invalid time keeps the active input.
    pub(super) fn accept(&mut self, focus: Focus) -> EditorOutcome {
        let Some(input) = &self.input else {
            return EditorOutcome::Rejected;
        };
        let text = input.text();
        let value = if !focus.is_time() {
            FieldValue::Text(text)
        } else if text.is_empty() {
            FieldValue::Time(None)
        } else {
            match TimeOfDay::parse_hhmm(&text) {
                Some(time) => FieldValue::Time(Some(time)),
                None => return EditorOutcome::Invalid(invalid_time_message(&text)),
            }
        };
        self.input = None;
        EditorOutcome::Accepted {
            value,
            then: AfterAccepting::Stay,
        }
    }

    /// Accepts `text` as input for the field at `focus`, replacing any
    /// active input; if it isn't accepted, the previous input stays.
    pub(super) fn accept_text(&mut self, focus: Focus, text: &str) -> EditorOutcome {
        let previous = self.input.replace(ActiveInput::with_text(text));
        let outcome = self.accept(focus);
        if matches!(outcome, EditorOutcome::Invalid(_)) {
            self.input = previous;
        }
        outcome
    }

    /// Returns the earlier project suggested while editing Project with the cursor at
    /// the end of the active input, once something was typed or deleted in
    /// it; shown as ghost text, taken with →, Tab/Shift+Tab, Ctrl+Enter and
    /// Ctrl+Shift+Enter.
    /// Owned, so the active input can change while it is held.
    pub(super) fn project_suggestion(&self, focus: Focus, timesheet: &Timesheet) -> Option<String> {
        self.input
            .as_ref()
            .filter(|input| {
                focus.field() == Some(Field::Project)
                    && input.is_cursor_at_end()
                    && input.is_changed()
            })
            .and_then(|input| timesheet.project_suggestion(&input.text()))
            .map(str::to_owned)
    }

    /// Fills in the project suggestion, if there is one, keeping the cursor
    /// at the end. Returns whether there was one.
    fn take_project_suggestion(&mut self, focus: Focus, timesheet: &Timesheet) -> bool {
        let suggestion = self.project_suggestion(focus, timesheet);
        if let (Some(project), Some(input)) = (&suggestion, &mut self.input) {
            input.replace_with(project);
        }
        suggestion.is_some()
    }

    /// Applies an editing key or types a character the focused field takes.
    fn edit(&mut self, key: KeyEvent, focus: Focus) {
        if let Some(input) = &mut self.input
            && !input.apply_editing_key(key)
            && let KeyCode::Char(c) = key.code
            && Modifiers::of(key) == Modifiers::None
            && focus.accepts(c, input.len())
        {
            input.insert(c);
        }
    }
}
