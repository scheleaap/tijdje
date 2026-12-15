//! Dialogs that ask the user to choose between labeled buttons, and the
//! app-wide ones: saving before quitting, a file changed on disk and an
//! inconsistent day. A screen builds its own dialogs with the same `Dialog`.

use ratatui::crossterm::event::{KeyCode, KeyEvent};

use super::keys::Modifiers;

/// A button of an app-wide dialog: a step that the check flow carries out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlowAction {
    GoToDay,
    SaveAnyway,
    QuitAnyway,
    Save,
    DontSave,
    Overwrite,
    Cancel,
}

/// What the consistency-check dialog's middle button continues with,
/// regardless of the failing day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Anyway {
    Save,
    Quit,
}

/// How a dialog button shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonState {
    /// It can act, but isn't selected.
    Normal,
    /// It is selected: Enter presses it.
    Selected,
    /// It can't act: faint, without a blue hotkey.
    Disabled,
}

/// A dialog button as it shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShownButton {
    /// The label; its first letter is the hotkey.
    pub label: &'static str,
    /// How it shows.
    pub state: ButtonState,
}

/// A dialog with labeled buttons, each standing for an action of type `A`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dialog<A> {
    /// A short title, shown in the frame.
    pub title: &'static str,
    /// The full text, shown inside and wrapped if needed.
    pub message: String,
    pub buttons: Vec<(&'static str, A)>,
    pub selected: usize,
}

impl<A: Copy> Dialog<A> {
    /// The index of the selected button.
    pub fn selected_index(&self) -> usize {
        self.selected
    }

    /// How many buttons the dialog has.
    pub fn button_count(&self) -> usize {
        self.buttons.len()
    }

    /// Selects the button at `index`, or the last one if there aren't that many.
    pub fn select(&mut self, index: usize) {
        self.selected = index.min(self.buttons.len() - 1);
    }

    /// Selects the button to the left, stopping at the first.
    pub fn select_previous(&mut self) {
        self.selected = self.selected.saturating_sub(1);
    }

    /// Selects the button to the right, stopping at the last.
    pub fn select_next(&mut self) {
        self.select(self.selected + 1);
    }

    /// The selected button's action.
    pub fn selected_action(&self) -> A {
        self.buttons[self.selected].1
    }

    /// Uses `letter` as a hotkey, in any case: presses the one button whose
    /// label starts with it and returns its action. If several buttons start
    /// with it, selects the next of them after the selected button instead,
    /// wrapping around, and returns `None`.
    pub fn use_hotkey(&mut self, letter: char) -> Option<A> {
        let matching: Vec<usize> = self
            .buttons
            .iter()
            .enumerate()
            .filter(|(_, (label, _))| {
                label
                    .chars()
                    .next()
                    .is_some_and(|l| l.eq_ignore_ascii_case(&letter))
            })
            .map(|(i, _)| i)
            .collect();
        match matching.as_slice() {
            [] => None,
            [only] => Some(self.buttons[*only].1),
            _ => {
                self.selected = matching
                    .iter()
                    .copied()
                    .find(|&i| i > self.selected)
                    .unwrap_or(matching[0]);
                None
            }
        }
    }

    /// Handles a key: ←/→ select a button, Enter chooses the selected one, a
    /// letter is used as a hotkey (see `use_hotkey`), and Esc chooses
    /// `cancel`, the action that stands for dismissing the dialog. Keys with
    /// Ctrl, Alt or another modifier do nothing. Returns the chosen action, if
    /// any.
    pub fn handle_key(&mut self, key: KeyEvent, cancel: A) -> Option<A> {
        match key.code {
            _ if Modifiers::of(key) != Modifiers::None => None,
            KeyCode::Left => {
                self.select_previous();
                None
            }
            KeyCode::Right => {
                self.select_next();
                None
            }
            KeyCode::Enter => Some(self.selected_action()),
            KeyCode::Esc => Some(cancel),
            KeyCode::Char(c) => self.use_hotkey(c),
            _ => None,
        }
    }
}

impl Dialog<FlowAction> {
    pub fn save_before_quitting() -> Self {
        Self {
            title: "Quit",
            message: "Save before quitting?".to_owned(),
            buttons: vec![
                ("Save", FlowAction::Save),
                ("Don't save", FlowAction::DontSave),
                ("Cancel", FlowAction::Cancel),
            ],
            selected: 0,
        }
    }

    pub fn file_changed_on_disk() -> Self {
        Self {
            title: "File changed",
            message: "The file changed on disk since it was loaded or saved.".to_owned(),
            buttons: vec![
                ("Overwrite", FlowAction::Overwrite),
                ("Cancel", FlowAction::Cancel),
            ],
            selected: 0,
        }
    }

    /// Returns the dialog for a day that fails the consistency check, showing
    /// `problem`; `anyway` chooses the button that continues regardless
    /// ("Save anyway" or "Quit anyway").
    pub fn inconsistent_day(problem: String, anyway: Anyway) -> Self {
        let anyway = match anyway {
            Anyway::Save => ("Save anyway", FlowAction::SaveAnyway),
            Anyway::Quit => ("Quit anyway", FlowAction::QuitAnyway),
        };
        Self {
            title: "Consistency",
            message: problem,
            buttons: vec![
                ("Go to day", FlowAction::GoToDay),
                anyway,
                ("Cancel", FlowAction::Cancel),
            ],
            selected: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use ratatui::crossterm::event::KeyModifiers;

    use super::*;

    fn key(c: char) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE)
    }

    /// Save and Skip share the hotkey S; Cancel has its own.
    fn dialog_selecting(selected: usize) -> Dialog<u8> {
        Dialog {
            title: "Close",
            message: "Save the changes?".to_owned(),
            buttons: vec![("Save", 1), ("Skip", 2), ("Cancel", 3)],
            selected,
        }
    }

    #[test]
    fn a_shared_hotkey_selects_the_next_button_with_it_without_pressing() {
        // Given
        let mut dialog = dialog_selecting(0);

        // When
        let chosen = dialog.handle_key(key('s'), 3);

        // Then
        assert_eq!(chosen, None);
        assert_eq!(dialog.selected_index(), 1);
    }

    #[test]
    fn a_shared_hotkey_wraps_around_to_the_first_button_with_it() {
        // Given: Skip, the last button with S, is selected
        let mut dialog = dialog_selecting(1);

        // When
        let chosen = dialog.handle_key(key('s'), 3);

        // Then
        assert_eq!(chosen, None);
        assert_eq!(dialog.selected_index(), 0);
    }

    #[test]
    fn a_shared_hotkey_from_another_button_selects_the_first_button_with_it() {
        // Given: Cancel, which doesn't have S, is selected
        let mut dialog = dialog_selecting(2);

        // When
        let chosen = dialog.handle_key(key('s'), 3);

        // Then
        assert_eq!(chosen, None);
        assert_eq!(dialog.selected_index(), 0);
    }

    #[test]
    fn a_hotkey_of_one_button_presses_it() {
        // Given
        let mut dialog = dialog_selecting(0);

        // When
        let chosen = dialog.handle_key(key('c'), 3);

        // Then
        assert_eq!(chosen, Some(3));
    }
}
