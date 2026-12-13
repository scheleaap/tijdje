//! Dialogs that ask the user to choose between labeled buttons, and the
//! app-wide ones: saving before quitting, a file changed on disk and an
//! inconsistent day. A screen builds its own dialogs with the same `Dialog`.

use ratatui::crossterm::event::KeyCode;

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

    /// The action of the button whose label starts with `letter`, in any case.
    pub fn action_for_letter(&self, letter: char) -> Option<A> {
        self.buttons
            .iter()
            .find(|(label, _)| {
                label
                    .chars()
                    .next()
                    .is_some_and(|l| l.eq_ignore_ascii_case(&letter))
            })
            .map(|&(_, action)| action)
    }

    /// Handles a key: ←/→ select a button, Enter or a button's first letter
    /// chooses it, and Esc chooses `cancel`, the action that stands for
    /// dismissing the dialog. Returns the chosen action, if any.
    pub fn handle_key(&mut self, code: KeyCode, cancel: A) -> Option<A> {
        match code {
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
            KeyCode::Char(c) => self.action_for_letter(c),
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
