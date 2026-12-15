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
    domain::{BookedActivity, ComparedDay, SyncRange, SyncRangeKind, Timesheet, compare_with_moco},
    moco::{MocoError, RequestId},
};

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
    Button(SyncButton),
}

/// What `App` must do after a key in the dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SyncOutcome {
    Open,
    /// A new comparison must start: the sync range changed, or Retry was
    /// pressed.
    Compare,
    Close,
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

/// The dialog's state: the chosen sync range, the comparison and the focused
/// element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct SyncDialog {
    /// The day selected in the day list, which the sync range is around.
    selected: Date,
    pub range: RadioGroup<SyncRangeKind>,
    pub comparison: Comparison,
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
        self.fit_focus_to_buttons();
    }

    /// Returns the request and sync range of the running comparison, if
    /// any.
    pub fn comparing(&self) -> Option<(RequestId, SyncRange)> {
        match self.comparison {
            Comparison::Comparing { request, range, .. } => Some((request, range)),
            Comparison::Compared(_) | Comparison::Failed(_) => None,
        }
    }

    /// Whether the dialog waits for Moco.
    pub fn is_comparing(&self) -> bool {
        matches!(self.comparison, Comparison::Comparing { .. })
    }

    /// Advances the spinner while comparing.
    pub fn tick(&mut self) {
        if let Comparison::Comparing { ticks, .. } = &mut self.comparison {
            *ticks += 1;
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
                    Comparison::Compared(compare_with_moco(timesheet, range, activities, today))
                }
                Err(error) => Comparison::Failed(error.to_string()),
            };
        }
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
    /// radio group, ←/→ move between buttons, Enter presses the focused
    /// button (the default button in the radio group), a hotkey chooses a
    /// range or presses a button, and Esc cancels. Keys with modifiers do
    /// nothing.
    pub fn handle_key(&mut self, key: KeyEvent) -> SyncOutcome {
        match (key.code, self.focus) {
            _ if Modifiers::of(key) != Modifiers::None => SyncOutcome::Open,
            (KeyCode::Esc, _) => SyncOutcome::Close,
            (KeyCode::Tab, _) => self.tab(1),
            (KeyCode::BackTab, _) => self.tab(-1),
            (KeyCode::Up, SyncFocus::Range) => self.change_range(RadioGroup::choose_previous),
            (KeyCode::Down, SyncFocus::Range) => self.change_range(RadioGroup::choose_next),
            (KeyCode::Left, SyncFocus::Button(button)) => self.select_button(button, -1),
            (KeyCode::Right, SyncFocus::Button(button)) => self.select_button(button, 1),
            (KeyCode::Enter, SyncFocus::Range) => self.press(self.slots()[0].2),
            (KeyCode::Enter, SyncFocus::Button(button)) => self.press(button),
            (KeyCode::Char(c), _) => self.use_hotkey(c),
            _ => SyncOutcome::Open,
        }
    }

    /// Changes the chosen range with `change`; asks for a new comparison if
    /// it changed.
    fn change_range(&mut self, change: fn(&mut RadioGroup<SyncRangeKind>)) -> SyncOutcome {
        let before = self.range.chosen;
        change(&mut self.range);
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

    /// Chooses the range whose hotkey is `letter`, or else presses the
    /// enabled button with that hotkey.
    fn use_hotkey(&mut self, letter: char) -> SyncOutcome {
        let before = self.range.chosen;
        if self.range.use_hotkey(letter) {
            return self.outcome_of_range_change(before);
        }
        self.slots()
            .into_iter()
            .find(|&(_, hotkey, _)| hotkey == letter.to_ascii_lowercase())
            .map_or(SyncOutcome::Open, |(_, _, button)| self.press(button))
    }

    /// Moves focus `steps` places through the radio group and the enabled
    /// buttons, wrapping around.
    fn tab(&mut self, steps: isize) -> SyncOutcome {
        let stops: Vec<SyncFocus> = [SyncFocus::Range]
            .into_iter()
            .chain(self.enabled_buttons().map(SyncFocus::Button))
            .collect();
        let current = stops.iter().position(|&stop| stop == self.focus);
        let next = current.map_or(0, |i| {
            (i as isize + steps).rem_euclid(stops.len() as isize) as usize
        });
        self.focus = stops[next];
        SyncOutcome::Open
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

    /// Moves focus off a button that can no longer act, to the next enabled
    /// one.
    fn fit_focus_to_buttons(&mut self) {
        if let SyncFocus::Button(button) = self.focus
            && !self.is_enabled(button)
        {
            self.select_button(button, 1);
        }
    }

    /// Returns the buttons in screen order: the default button, Synchronize
    /// or, after a failed comparison, Retry in its place with the same
    /// hotkey; then Cancel.
    fn slots(&self) -> [ButtonSlot; 2] {
        let default = if matches!(self.comparison, Comparison::Failed(_)) {
            ("Retry", 's', SyncButton::Retry)
        } else {
            ("Synchronize", 's', SyncButton::Synchronize)
        };
        [default, ("Cancel", 'c', SyncButton::Cancel)]
    }

    /// Whether `button` can act. Synchronize can only once a comparison
    /// with Moco found sync differences, Retry only after it failed.
    fn is_enabled(&self, button: SyncButton) -> bool {
        match button {
            SyncButton::Synchronize => matches!(&self.comparison, Comparison::Compared(days)
                if days.iter().any(ComparedDay::is_sync_difference)),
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
    fn press(&self, button: SyncButton) -> SyncOutcome {
        match button {
            _ if !self.is_enabled(button) => SyncOutcome::Open,
            SyncButton::Synchronize => SyncOutcome::Open,
            SyncButton::Retry => SyncOutcome::Compare,
            SyncButton::Cancel => SyncOutcome::Close,
        }
    }
}
