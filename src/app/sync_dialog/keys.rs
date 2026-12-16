//! The Sync dialog's keys: moving focus, choosing a range, moving through
//! the table and pressing buttons.

use ratatui::crossterm::event::{KeyCode, KeyEvent};

use super::{SyncButton, SyncDialog, SyncFocus, SyncOutcome};
use crate::{
    app::{keys::Modifiers, radio_group::RadioGroup},
    domain::SyncRangeKind,
};

impl SyncDialog {
    /// Handles a key: Tab/Shift+Tab move focus, ↑/↓ change the range in the
    /// radio group or move the table's selection, ←/→ move between buttons,
    /// Enter presses the focused button (the default button in the radio
    /// group) or goes to the selected row's day, a hotkey chooses a range or
    /// presses a button, and Esc cancels like Cancel. Keys with modifiers do
    /// nothing.
    pub fn handle_key(&mut self, key: KeyEvent) -> SyncOutcome {
        match (key.code, self.focus) {
            _ if Modifiers::of(key) != Modifiers::None => SyncOutcome::StayOpen,
            (KeyCode::Esc, _) => self.cancel(),
            (KeyCode::Tab, _) => self.tab(1),
            (KeyCode::BackTab, _) => self.tab(-1),
            (KeyCode::Up, SyncFocus::Range) => self.change_range(RadioGroup::choose_previous),
            (KeyCode::Down, SyncFocus::Range) => self.change_range(RadioGroup::choose_next),
            (KeyCode::Up, SyncFocus::Table) => self.select_row(-1),
            (KeyCode::Down, SyncFocus::Table) => self.select_row(1),
            (KeyCode::Left, SyncFocus::Button(button)) => self.select_button(button, -1),
            (KeyCode::Right, SyncFocus::Button(button)) => self.select_button(button, 1),
            (KeyCode::Enter, SyncFocus::Range) => self.press(self.button_slots()[0].button),
            (KeyCode::Enter, SyncFocus::Table) => self.go_to_selected_day(),
            (KeyCode::Enter, SyncFocus::Button(button)) => self.press(button),
            (KeyCode::Char(c), _) => self.use_hotkey(c),
            _ => SyncOutcome::StayOpen,
        }
    }

    /// Changes the chosen range with `change` unless the range is locked;
    /// asks for a new comparison if it changed.
    fn change_range(&mut self, change: fn(&mut RadioGroup<SyncRangeKind>)) -> SyncOutcome {
        let changed = !self.range_locked() && self.range.change(change);
        outcome_of_range_change(changed)
    }

    /// Chooses the range whose hotkey is `letter` unless the range is
    /// locked, or else presses the button with that hotkey. Once the sync
    /// is done, choosing the range already chosen compares again too.
    fn use_hotkey(&mut self, letter: char) -> SyncOutcome {
        let compare_again = self.sync_done();
        let range_change = if self.range_locked() {
            None
        } else {
            self.range.use_hotkey(letter)
        };
        range_change.map_or_else(
            || self.press_hotkey(letter),
            |changed| outcome_of_range_change(changed || compare_again),
        )
    }

    /// Presses the button whose hotkey is `letter`, if any.
    fn press_hotkey(&mut self, letter: char) -> SyncOutcome {
        self.button_slots()
            .into_iter()
            .find(|slot| slot.has_hotkey(letter))
            .map_or(SyncOutcome::StayOpen, |slot| self.press(slot.button))
    }

    /// Moves focus `steps` places through the radio group, the table if it
    /// has day rows, and the enabled buttons, wrapping around.
    fn tab(&mut self, steps: isize) -> SyncOutcome {
        let table = (!self.day_rows().is_empty()).then_some(SyncFocus::Table);
        let stops: Vec<SyncFocus> = [SyncFocus::Range]
            .into_iter()
            .chain(table)
            .chain(self.enabled_buttons().map(SyncFocus::Button))
            .collect();
        let current = stops.iter().position(|&stop| stop == self.focus);
        let next = current.map_or(0, |i| {
            (i as isize + steps).rem_euclid(stops.len() as isize) as usize
        });
        self.focus = stops[next];
        SyncOutcome::StayOpen
    }

    /// Selects the day row `steps` rows from the selected one, stopping at
    /// the first and the last, and scrolls the table to keep it in view.
    fn select_row(&mut self, steps: isize) -> SyncOutcome {
        self.table.select(steps, self.day_rows().len());
        SyncOutcome::StayOpen
    }

    /// Returns going to the selected day row's day; nothing while the sync
    /// runs.
    fn go_to_selected_day(&self) -> SyncOutcome {
        self.day_rows()
            .get(self.table.selected())
            .filter(|_| !self.is_syncing())
            .map_or(SyncOutcome::StayOpen, |day| SyncOutcome::GoTo(day.date))
    }

    /// Selects the enabled button `steps` places from `button`, stopping at
    /// the first and the last.
    pub(super) fn select_button(&mut self, button: SyncButton, steps: isize) -> SyncOutcome {
        let buttons: Vec<SyncButton> = self.enabled_buttons().collect();
        let current = buttons.iter().position(|&b| b == button).unwrap_or(0) as isize;
        let next = (current + steps).clamp(0, buttons.len() as isize - 1) as usize;
        self.focus = SyncFocus::Button(buttons[next]);
        SyncOutcome::StayOpen
    }

    /// Returns what pressing `button` means; a disabled button does nothing.
    fn press(&mut self, button: SyncButton) -> SyncOutcome {
        match button {
            _ if !self.is_enabled(button) => SyncOutcome::StayOpen,
            SyncButton::Synchronize => self.start_sync(),
            SyncButton::Retry => SyncOutcome::Compare,
            SyncButton::Cancel => self.cancel(),
        }
    }

    /// Returns closing the dialog, unless a sync runs: then stops it after
    /// the day being written, and the dialog stays open to show how that
    /// day went.
    fn cancel(&mut self) -> SyncOutcome {
        match &mut self.sync {
            Some(sync) if !sync.is_done() => {
                sync.stop();
                SyncOutcome::StayOpen
            }
            _ => SyncOutcome::Close,
        }
    }
}

/// Returns `Compare` if the chosen range `changed`, or else `StayOpen`.
fn outcome_of_range_change(changed: bool) -> SyncOutcome {
    if changed {
        SyncOutcome::Compare
    } else {
        SyncOutcome::StayOpen
    }
}
