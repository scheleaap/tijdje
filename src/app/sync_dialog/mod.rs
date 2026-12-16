//! The "Sync with Moco" dialog: the sync range as a radio group, a table of
//! sync differences, and the buttons Synchronize (Retry after a failed
//! comparison) and Cancel. It has no input fields, so hotkeys work without
//! Alt.
//!
//! Its parts each keep one piece of state: the range choice, the
//! comparison, the sync, the table's selection and the buttons. This module
//! ties them together; `keys` handles the keyboard and `view` answers what
//! to draw.

mod buttons;
mod comparison;
mod keys;
mod range_choice;
mod spinner;
mod sync_run;
mod table;
mod view;

use jiff::civil::Date;

use buttons::{ButtonSlot, SyncButton, button_slots};
pub(super) use comparison::{Comparison, ComparisonRequest};
use range_choice::RangeChoice;
use spinner::Spinner;
use sync_run::SyncRun;
pub(super) use sync_run::WriteStatus;
use table::DayTable;
pub(super) use table::SHOWN_DAY_ROWS;
pub(super) use view::ShownDayRow;

use crate::{
    app::ports::{MocoError, RequestId},
    domain::{ActivityWrite, BookedActivity, ComparedDay, Timesheet},
};

/// The dialog's element with focus. The table is never focused while it has
/// no rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SyncFocus {
    Range,
    Table,
    Button(SyncButton),
}

/// What `App` must do after a key in the dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SyncOutcome {
    /// Nothing: the dialog stays open.
    StayOpen,
    /// A new comparison must start: the sync range changed, or Retry was
    /// pressed.
    Compare,
    /// The sync started: its first day must be written.
    Synchronize,
    /// The dialog closes.
    Close,
    /// The dialog closes without syncing, and the day list selects this day.
    GoTo(Date),
}

/// The dialog's state: the chosen sync range, the comparison, the sync, the
/// table's selection and the focused element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct SyncDialog {
    range: RangeChoice,
    comparison: Comparison,
    /// The sync of the comparison's sync differences; while it runs, the
    /// range is locked, and Synchronize until a new comparison.
    sync: Option<SyncRun>,
    table: DayTable,
    focus: SyncFocus,
}

impl SyncDialog {
    /// Creates the dialog as it opens around the `selected` day: Selected
    /// week chosen, the radio group focused, and comparing that week with
    /// Moco as `request`.
    pub fn new(selected: Date, request: RequestId) -> Self {
        let range = RangeChoice::new(selected);
        Self {
            comparison: Comparison::start(request, range.range()),
            range,
            sync: None,
            table: DayTable::default(),
            focus: SyncFocus::Range,
        }
    }

    /// Starts comparing the chosen sync range with Moco as `request`;
    /// results of earlier requests and a done sync are dropped.
    pub fn start_comparison(&mut self, request: RequestId) {
        self.comparison = Comparison::start(request, self.range.range());
        self.sync = None;
        self.table = DayTable::default();
        self.fit_focus();
    }

    /// Returns the request of the running comparison, if any.
    pub fn comparison_request(&self) -> Option<ComparisonRequest> {
        self.comparison.request()
    }

    /// Compares `timesheet` with the `activities` Moco booked, or shows why
    /// fetching them failed, if they answer the current `request`; otherwise
    /// ignores them.
    pub fn compare_with_booked(
        &mut self,
        request: RequestId,
        activities: Result<&[BookedActivity], &MocoError>,
        timesheet: &Timesheet,
        today: Date,
    ) {
        self.comparison
            .receive(request, activities, timesheet, today);
    }

    /// Marks the next sync difference as written by `request` and returns
    /// its writes; `None` once none is left, the sync was stopped, or
    /// without a sync.
    pub fn write_next_day(&mut self, request: RequestId) -> Option<Vec<ActivityWrite>> {
        self.sync.as_mut()?.write_next(request)
    }

    /// Records `result` for the day written by `request`. Returns whether
    /// it answered the current request, so the next day can be written.
    pub fn record_written(&mut self, request: RequestId, result: Result<(), MocoError>) -> bool {
        self.sync
            .as_mut()
            .is_some_and(|sync| sync.finish(request, result))
    }

    /// Returns whether the dialog waits for Moco: comparing, or writing a
    /// day.
    pub fn is_waiting(&self) -> bool {
        self.comparison.request().is_some() || self.sync.as_ref().is_some_and(SyncRun::is_writing)
    }

    /// Advances the spinners while comparing or syncing.
    pub fn tick(&mut self) {
        self.comparison.tick();
        if let Some(sync) = &mut self.sync {
            sync.tick();
        }
    }

    /// Returns whether the range is locked: while a sync runs.
    fn range_locked(&self) -> bool {
        self.is_syncing()
    }

    /// Returns whether a sync runs: started and not done.
    fn is_syncing(&self) -> bool {
        self.sync.as_ref().is_some_and(|sync| !sync.is_done())
    }

    /// Returns whether a sync ran and is done.
    fn sync_done(&self) -> bool {
        self.sync.as_ref().is_some_and(SyncRun::is_done)
    }

    /// Returns the days the table has a row for.
    fn day_rows(&self) -> &[ComparedDay] {
        self.comparison.days()
    }

    /// Returns the buttons in screen order.
    fn button_slots(&self) -> [ButtonSlot; 2] {
        button_slots(self.comparison.error().is_some(), self.sync_done())
    }

    /// Returns whether `button` can act. Synchronize can only once a
    /// comparison with Moco found sync differences, until the sync starts;
    /// Retry only after the comparison failed.
    fn is_enabled(&self, button: SyncButton) -> bool {
        match button {
            SyncButton::Synchronize => {
                self.sync.is_none() && self.comparison.has_sync_differences()
            }
            SyncButton::Retry => self.comparison.error().is_some(),
            SyncButton::Cancel => true,
        }
    }

    /// Returns the enabled buttons in screen order.
    fn enabled_buttons(&self) -> impl Iterator<Item = SyncButton> {
        self.button_slots()
            .into_iter()
            .map(|slot| slot.button)
            .filter(|&button| self.is_enabled(button))
    }

    /// Starts syncing the compared sync differences.
    fn start_sync(&mut self) -> SyncOutcome {
        if let Comparison::Compared { days, booked } = &self.comparison {
            self.sync = Some(SyncRun::new(days, booked));
        }
        self.fit_focus();
        SyncOutcome::Synchronize
    }

    /// Moves focus off an element that can no longer act: off a table
    /// without day rows, to the radio group, and off a disabled button, to
    /// the next enabled one.
    fn fit_focus(&mut self) {
        if self.focus == SyncFocus::Table && self.day_rows().is_empty() {
            self.focus = SyncFocus::Range;
        }
        if let SyncFocus::Button(button) = self.focus
            && !self.is_enabled(button)
        {
            self.select_button(button, 1);
        }
    }
}
