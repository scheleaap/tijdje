//! The "Sync with Moco" dialog: the sync range as a radio group, a table of
//! sync differences, and the buttons Synchronize (Retry after a failed
//! comparison) and Cancel. It has no input fields, so hotkeys work without
//! Alt.

use jiff::civil::Date;
use ratatui::crossterm::event::{KeyCode, KeyEvent};

use super::{
    dialog::ButtonState,
    keys::Modifiers,
    radio_group::{RadioGroup, RadioOption},
};
use crate::{
    app::ports::{MocoError, RequestId},
    domain::{BookedActivity, ComparedDay, SyncRange, SyncRangeKind, Timesheet, compare_with_moco},
};

mod sync_run;
mod syncing;

use sync_run::SyncRun;
pub(super) use sync_run::WriteStatus;

/// A button of the dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SyncButton {
    Synchronize,
    /// Takes Synchronize's place after a failed comparison.
    Retry,
    Cancel,
}

/// A button as the dialog shows it: its label, its hotkey and the button.
type ButtonSlot = (&'static str, char, SyncButton);

/// The dialog's element with focus. The table is never focused while it has
/// no rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SyncFocus {
    Range,
    Table,
    Button(SyncButton),
}

/// The number of day rows the table shows at once, below its column
/// headers.
pub(super) const SHOWN_DAY_ROWS: usize = 5;

/// What `App` must do after a key in the dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SyncOutcome {
    Open,
    /// A new comparison must start: the sync range changed, or Retry was
    /// pressed.
    Compare,
    /// The sync started: its first day must be written.
    Synchronize,
    Close,
    /// The dialog closes without syncing, and the day list selects this day.
    GoTo(Date),
}

/// Where the comparison with Moco stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Comparison {
    /// Waiting for Moco's answer to `request` about `range`; `ticks` counts
    /// the clock ticks since, to animate the spinner.
    Comparing {
        request: RequestId,
        range: SyncRange,
        ticks: usize,
    },
    /// The days that need attention: sync differences and excluded days.
    Compared(Vec<ComparedDay>),
    /// Moco could not be asked, for the reason given.
    Failed(String),
}

/// The dialog's state: the chosen sync range, the comparison, the selected
/// row of its table and the focused element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct SyncDialog {
    /// The day selected in the day list, which the sync range is around.
    selected: Date,
    pub range: RadioGroup<SyncRangeKind>,
    pub comparison: Comparison,
    /// The activities Moco booked in the compared range, which a sync
    /// reconciles.
    booked: Vec<BookedActivity>,
    /// The sync of the comparison's sync differences; from its start on,
    /// the range and Synchronize are locked.
    sync: Option<SyncRun>,
    /// The index of the selected day row of the table.
    selected_row: usize,
    /// The index of the topmost day row shown; the table scrolls to keep
    /// the selected row among the [`SHOWN_DAY_ROWS`] from here.
    first_shown_row: usize,
    focus: SyncFocus,
}

impl SyncDialog {
    /// The dialog as it opens around the `selected` day: Selected week
    /// chosen, the radio group focused, and comparing that week with Moco as
    /// `request`.
    pub fn new(selected: Date, request: RequestId) -> Self {
        let option = |label, hotkey, value| RadioOption {
            label,
            hotkey,
            value,
        };
        let mut dialog = Self {
            selected,
            range: RadioGroup {
                options: vec![
                    option("Selected day", 9, SyncRangeKind::Day),
                    option("Selected week", 9, SyncRangeKind::Week),
                    option("Selected month", 9, SyncRangeKind::Month),
                ],
                chosen: 1,
            },
            comparison: Comparison::Compared(Vec::new()),
            booked: Vec::new(),
            sync: None,
            selected_row: 0,
            first_shown_row: 0,
            focus: SyncFocus::Range,
        };
        dialog.start_comparison(request);
        dialog
    }

    /// Starts comparing the chosen sync range with Moco as `request`;
    /// results of earlier requests are ignored from now on.
    pub fn start_comparison(&mut self, request: RequestId) {
        let kind = self.range.options[self.range.chosen].value;
        self.comparison = Comparison::Comparing {
            request,
            range: SyncRange::new(self.selected, kind),
            ticks: 0,
        };
        self.selected_row = 0;
        self.first_shown_row = 0;
        self.fit_focus();
    }

    /// Returns the request and sync range of the running comparison, if
    /// any.
    pub fn comparing(&self) -> Option<(RequestId, SyncRange)> {
        match self.comparison {
            Comparison::Comparing { request, range, .. } => Some((request, range)),
            Comparison::Compared(_) | Comparison::Failed(_) => None,
        }
    }

    /// Compares `timesheet` with the `activities` Moco booked, or shows why
    /// fetching them failed, if they answer the current `request`; otherwise
    /// ignores them.
    pub fn show_booked(
        &mut self,
        request: RequestId,
        activities: Result<&[BookedActivity], &MocoError>,
        timesheet: &Timesheet,
        today: Date,
    ) {
        if let Comparison::Comparing {
            request: current,
            range,
            ..
        } = self.comparison
            && current == request
        {
            self.comparison = match activities {
                Ok(activities) => {
                    self.booked = activities.to_vec();
                    Comparison::Compared(compare_with_moco(timesheet, range, activities, today))
                }
                Err(error) => Comparison::Failed(error.to_string()),
            };
        }
    }

    /// Returns the index of the selected day row while the table has focus.
    pub fn focused_row(&self) -> Option<usize> {
        (self.focus == SyncFocus::Table).then_some(self.selected_row)
    }

    /// Returns the day rows the table shows, scrolled to keep the selected
    /// row in view, each with its index; none while comparing.
    pub fn shown_day_rows(&self) -> impl Iterator<Item = (usize, &ComparedDay)> {
        self.day_rows()
            .enumerate()
            .skip(self.first_shown_row)
            .take(SHOWN_DAY_ROWS)
    }

    /// Whether the radio group has focus.
    pub fn range_focused(&self) -> bool {
        self.focus == SyncFocus::Range
    }

    /// Returns the buttons in screen order, each with its label and how it
    /// shows.
    pub fn buttons(&self) -> Vec<(&'static str, ButtonState)> {
        self.slots()
            .into_iter()
            .map(|(label, _, button)| {
                let state = if !self.is_enabled(button) {
                    ButtonState::Disabled
                } else if self.focus == SyncFocus::Button(button) {
                    ButtonState::Selected
                } else {
                    ButtonState::Normal
                };
                (label, state)
            })
            .collect()
    }

    /// Handles a key: Tab/Shift+Tab move focus, ↑/↓ change the range in the
    /// radio group or move the table's selection, ←/→ move between buttons,
    /// Enter presses the focused button (the default button in the radio
    /// group) or goes to the selected row's day, a hotkey chooses a range or
    /// presses a button, and Esc cancels like Cancel. Keys with modifiers do
    /// nothing.
    pub fn handle_key(&mut self, key: KeyEvent) -> SyncOutcome {
        match (key.code, self.focus) {
            _ if Modifiers::of(key) != Modifiers::None => SyncOutcome::Open,
            (KeyCode::Esc, _) => self.cancel(),
            (KeyCode::Tab, _) => self.tab(1),
            (KeyCode::BackTab, _) => self.tab(-1),
            (KeyCode::Up, SyncFocus::Range) => self.change_range(RadioGroup::choose_previous),
            (KeyCode::Down, SyncFocus::Range) => self.change_range(RadioGroup::choose_next),
            (KeyCode::Up, SyncFocus::Table) => self.select_row(-1),
            (KeyCode::Down, SyncFocus::Table) => self.select_row(1),
            (KeyCode::Left, SyncFocus::Button(button)) => self.select_button(button, -1),
            (KeyCode::Right, SyncFocus::Button(button)) => self.select_button(button, 1),
            (KeyCode::Enter, SyncFocus::Range) => self.press(self.slots()[0].2),
            (KeyCode::Enter, SyncFocus::Table) => self.go_to_selected_day(),
            (KeyCode::Enter, SyncFocus::Button(button)) => self.press(button),
            (KeyCode::Char(c), _) => self.use_hotkey(c),
            _ => SyncOutcome::Open,
        }
    }

    /// Changes the chosen range with `change`; asks for a new comparison if
    /// it changed. The range is locked once the sync started.
    fn change_range(&mut self, change: fn(&mut RadioGroup<SyncRangeKind>)) -> SyncOutcome {
        let before = self.range.chosen;
        if self.sync.is_none() {
            change(&mut self.range);
        }
        self.outcome_of_range_change(before)
    }

    /// Returns `Compare` if the chosen range is no longer `before`.
    fn outcome_of_range_change(&self, before: usize) -> SyncOutcome {
        if self.range.chosen == before {
            SyncOutcome::Open
        } else {
            SyncOutcome::Compare
        }
    }

    /// Chooses the range whose hotkey is `letter` unless the range is
    /// locked, or else presses the enabled button with that hotkey.
    fn use_hotkey(&mut self, letter: char) -> SyncOutcome {
        let before = self.range.chosen;
        if self.sync.is_none() && self.range.use_hotkey(letter) {
            return self.outcome_of_range_change(before);
        }
        self.slots()
            .into_iter()
            .find(|&(_, hotkey, _)| hotkey == letter.to_ascii_lowercase())
            .map_or(SyncOutcome::Open, |(_, _, button)| self.press(button))
    }

    /// Moves focus `steps` places through the radio group, the table if it
    /// has day rows, and the enabled buttons, wrapping around.
    fn tab(&mut self, steps: isize) -> SyncOutcome {
        let table = self.day_rows().next().map(|_| SyncFocus::Table);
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
        SyncOutcome::Open
    }

    /// Selects the day row `steps` rows from the selected one, stopping at
    /// the first and the last, and scrolls the table to keep it in view.
    fn select_row(&mut self, steps: isize) -> SyncOutcome {
        let last = self.day_rows().count().saturating_sub(1);
        self.selected_row = self.selected_row.saturating_add_signed(steps).min(last);
        self.first_shown_row = self.first_shown_row.clamp(
            (self.selected_row + 1).saturating_sub(SHOWN_DAY_ROWS),
            self.selected_row,
        );
        SyncOutcome::Open
    }

    /// Returns going to the selected day row's day; nothing while the sync
    /// runs.
    fn go_to_selected_day(&self) -> SyncOutcome {
        let syncing = self.sync.as_ref().is_some_and(|sync| !sync.is_done());
        self.day_rows()
            .nth(self.selected_row)
            .filter(|_| !syncing)
            .map_or(SyncOutcome::Open, |day| SyncOutcome::GoTo(day.date))
    }

    /// Selects the enabled button `steps` places from `button`, stopping at
    /// the first and the last.
    fn select_button(&mut self, button: SyncButton, steps: isize) -> SyncOutcome {
        let buttons: Vec<SyncButton> = self.enabled_buttons().collect();
        let current = buttons.iter().position(|&b| b == button).unwrap_or(0) as isize;
        let next = (current + steps).clamp(0, buttons.len() as isize - 1) as usize;
        self.focus = SyncFocus::Button(buttons[next]);
        SyncOutcome::Open
    }

    /// Moves focus off an element that can no longer act: off a table
    /// without day rows, to the first enabled button, and off a disabled
    /// button, to the next enabled one.
    fn fit_focus(&mut self) {
        if self.focus == SyncFocus::Table && self.day_rows().next().is_none() {
            let first_button = self.enabled_buttons().next();
            self.focus = first_button.map_or(SyncFocus::Range, SyncFocus::Button);
        }
        if let SyncFocus::Button(button) = self.focus
            && !self.is_enabled(button)
        {
            self.select_button(button, 1);
        }
    }

    /// Returns the days the table has a row for: none while comparing or
    /// after a failed comparison.
    fn day_rows(&self) -> impl Iterator<Item = &ComparedDay> {
        match &self.comparison {
            Comparison::Compared(days) => days.iter(),
            Comparison::Comparing { .. } | Comparison::Failed(_) => [].iter(),
        }
    }

    /// Returns the buttons in screen order: the default button, Synchronize
    /// or, after a failed comparison, Retry in its place; then Cancel, or
    /// Close once the sync is done.
    fn slots(&self) -> [ButtonSlot; 2] {
        let default = if matches!(self.comparison, Comparison::Failed(_)) {
            ("Retry", 'r', SyncButton::Retry)
        } else {
            ("Synchronize", 's', SyncButton::Synchronize)
        };
        let cancel = if self.sync.as_ref().is_some_and(SyncRun::is_done) {
            "Close"
        } else {
            "Cancel"
        };
        [default, (cancel, 'c', SyncButton::Cancel)]
    }

    /// Whether `button` can act. Synchronize can only once a comparison
    /// with Moco found sync differences, until the sync starts; Retry only
    /// after the comparison failed.
    fn is_enabled(&self, button: SyncButton) -> bool {
        match button {
            SyncButton::Synchronize => {
                self.sync.is_none()
                    && matches!(&self.comparison, Comparison::Compared(days)
                        if days.iter().any(ComparedDay::is_sync_difference))
            }
            SyncButton::Retry => matches!(self.comparison, Comparison::Failed(_)),
            SyncButton::Cancel => true,
        }
    }

    /// Returns the enabled buttons in screen order.
    fn enabled_buttons(&self) -> impl Iterator<Item = SyncButton> {
        self.slots()
            .into_iter()
            .map(|(_, _, button)| button)
            .filter(|&button| self.is_enabled(button))
    }

    /// Returns what pressing `button` means; a disabled button does nothing.
    fn press(&mut self, button: SyncButton) -> SyncOutcome {
        match button {
            _ if !self.is_enabled(button) => SyncOutcome::Open,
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
                SyncOutcome::Open
            }
            _ => SyncOutcome::Close,
        }
    }
}
