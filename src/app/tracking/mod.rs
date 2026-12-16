//! The Tracking screen: the selected day, the focus, the active input and
//! the tracking keys. The day list and the period panel draw it, side by
//! side (see `layout`); the frame around them lives in `app::render`.

mod day_list;
mod dialogs;
pub(super) mod field_editor;
mod field_values;
mod layout;
mod navigation;
mod period_editing;
mod period_ops;
mod period_panel;
mod viewport;

use jiff::civil::Date;
use ratatui::crossterm::event::KeyEvent;

use self::{
    dialogs::{DialogOutcome, ScreenDialog},
    navigation::FocusNavigation,
    period_editing::PeriodEditing,
    viewport::Viewport,
};
use super::{
    focus::Focus,
    keys::{GlobalKey, Modifiers, ScreenKey, TrackingKey},
    screen::{ScreenContext, ScreenOutcome},
};
use crate::domain::{ConsistencyProblem, Timesheet, calendar};

/// The Tracking screen: the day list on the left and the selected day's
/// periods on the right.
pub(super) struct TrackingScreen {
    /// The selected day; a field of the right panel always has focus.
    navigation: FocusNavigation,
    /// The field editor and accepted changes to the selected day.
    editing: PeriodEditing,
    /// How far the day list and the period panel are scrolled.
    viewport: Viewport,
    /// Periods of the selected day that failed the consistency check; cleared
    /// at the next key press, like the notification.
    pub(super) highlighted: Vec<usize>,
    /// The dialog open over the screen, which then has the keyboard.
    dialog: Option<ScreenDialog>,
}

impl TrackingScreen {
    /// Starts on the day the day list starts on for `today`.
    pub(super) fn new(today: Date) -> Self {
        Self {
            navigation: FocusNavigation::new(calendar::start_day(today)),
            editing: PeriodEditing::default(),
            viewport: Viewport::default(),
            highlighted: Vec::new(),
            dialog: None,
        }
    }

    /// Returns the selected day.
    pub(super) fn selected_day(&self) -> Date {
        self.navigation.selected()
    }

    /// Returns the focused field in the right panel.
    pub(super) fn focus(&self) -> Focus {
        self.navigation.focus()
    }

    /// Returns whether the focused field is being edited.
    pub(super) fn is_editing(&self) -> bool {
        self.editing.is_editing()
    }

    /// Unhighlights the periods that failed the consistency check.
    pub(super) fn clear_highlight(&mut self) {
        self.highlighted.clear();
    }

    /// Moves focus from From or To to the part-of-day field if the focused
    /// period has a part of day, and from the part-of-day field to From if it
    /// hasn't.
    pub(super) fn fit_focus_to_period(&mut self, timesheet: &Timesheet) {
        self.navigation.fit_to_period(timesheet);
    }

    /// Keeps focus on the same period after the selected day was sorted;
    /// `moved` gives each old period index its new one (`None` if removed).
    /// If the focused period was removed, focus moves to From of the first
    /// period. The day note keeps focus.
    pub(super) fn follow_moved_periods(&mut self, moved: &[Option<usize>]) {
        self.navigation.follow_moved_periods(moved);
    }

    /// Handles a key while `App` has nothing open over the screen: the
    /// screen's open dialog takes every key, so global keys do nothing.
    /// Otherwise a `ScreenKey` first, then the active input while editing,
    /// else a global key, a tracking key or field navigation. Focus is always
    /// in the right panel; the left panel has no keys of its own.
    pub(super) fn handle_key(&mut self, key: KeyEvent, cx: &mut ScreenContext) -> ScreenOutcome {
        if let Some(dialog) = &mut self.dialog {
            let outcome = dialog.handle_key(key, cx);
            self.finish_dialog(outcome, cx);
            return ScreenOutcome::Continue;
        }
        match ScreenKey::of(key, self.focus().period().is_some()) {
            Some(screen_key) => {
                self.handle_screen_key(screen_key, cx);
                ScreenOutcome::Continue
            }
            None if self.editing.is_editing() => {
                self.editing.handle_key(key, &mut self.navigation, cx);
                ScreenOutcome::Continue
            }
            None => self.handle_tracking_key(key, cx),
        }
    }

    /// Handles keys of the Tracking screen that work while editing too.
    fn handle_screen_key(&mut self, key: ScreenKey, cx: &mut ScreenContext) {
        match key {
            ScreenKey::Copy => self.editing.copy(&self.navigation, cx),
            ScreenKey::Paste => self.editing.paste(&mut self.navigation, cx),
            ScreenKey::Define(definition) => {
                self.editing.define(definition, &mut self.navigation, cx)
            }
        }
    }

    /// Handles keys while not editing: a global key goes back to `App`; then a
    /// tracking key, or else field navigation.
    fn handle_tracking_key(&mut self, key: KeyEvent, cx: &mut ScreenContext) -> ScreenOutcome {
        match (GlobalKey::of(key), TrackingKey::of(key)) {
            (Some(global_key), _) => ScreenOutcome::Global(global_key),
            (None, Some(tracking_key)) => {
                self.run_tracking_key(tracking_key, cx);
                ScreenOutcome::Continue
            }
            (None, None) => {
                self.navigation
                    .handle_key(key.code, Modifiers::of(key), cx.session.timesheet());
                ScreenOutcome::Continue
            }
        }
    }

    /// Carries out a tracking key.
    fn run_tracking_key(&mut self, tracking_key: TrackingKey, cx: &mut ScreenContext) {
        match tracking_key {
            TrackingKey::LeaveDay(day_after) => {
                self.leave_day_for(day_after(self.selected_day()), cx)
            }
            TrackingKey::GoToDate => self.dialog = Some(ScreenDialog::go_to_date()),
            TrackingKey::DownOrAddPeriod => self.editing.down_or_add(&mut self.navigation, cx),
            TrackingKey::EditOrToggle => self.editing.edit_or_toggle(&mut self.navigation, cx),
            TrackingKey::DeletePeriod => {
                let day = cx.session.timesheet().day(self.selected_day());
                self.dialog = ScreenDialog::delete_period(day, self.focus());
            }
            TrackingKey::ClearField => self.editing.clear(&mut self.navigation, cx),
            TrackingKey::Type(c) => self.editing.start_typing(&self.navigation, c),
        }
    }

    /// Selects the day `date` that undo or redo just put back (see
    /// `FocusNavigation::restored`).
    pub(super) fn show_restored(&mut self, date: Date, timesheet: &Timesheet) {
        if self.navigation.restored(date, timesheet) {
            self.viewport.reset_periods();
        }
    }

    /// Selects `date`, unless the selected day was changed in this session
    /// and fails the consistency check: then it stays selected, with a
    /// notification and its offending periods highlighted. Either way, a
    /// changed selected day is sorted and its empty periods removed first
    /// (not an undo step).
    fn leave_day_for(&mut self, date: Date, cx: &mut ScreenContext) {
        let selected = self.selected_day();
        if cx.session.was_changed(selected) {
            let moved = cx.session.tidy_day(selected);
            self.navigation.follow_moved_periods(&moved);
            let day = cx.session.timesheet().day(selected);
            if let Some(problem) = day.check(selected, cx.today) {
                cx.notification.show(self.highlight(problem));
                return;
            }
        }
        self.select_day(date);
    }

    /// Selects `date` and highlights the problem's periods; returns the
    /// problem's notification.
    pub(super) fn show_problem(&mut self, date: Date, problem: ConsistencyProblem) -> String {
        self.select_day(date);
        self.highlight(problem)
    }

    /// Highlights the problem's periods; returns its notification.
    fn highlight(&mut self, problem: ConsistencyProblem) -> String {
        self.highlighted = problem.periods;
        problem.message
    }

    /// Leaves the selected day for `date` like other day navigation. If
    /// `date` isn't in the day list as last shown, the list is laid out
    /// afresh around it, as on startup, instead of scrolling there.
    pub(super) fn go_to_day(&mut self, date: Date, cx: &mut ScreenContext) {
        let visible = self.viewport.shows_day(date);
        self.leave_day_for(date, cx);
        if !visible && self.selected_day() == date {
            self.viewport.relayout_days();
        }
    }

    /// Closes the screen's dialog unless it stays open, and carries out what
    /// was chosen in it.
    fn finish_dialog(&mut self, outcome: DialogOutcome, cx: &mut ScreenContext) {
        let dialog = self.dialog.take();
        match outcome {
            DialogOutcome::Open => self.dialog = dialog,
            DialogOutcome::Close => {}
            DialogOutcome::DeletePeriod => self.editing.delete_focused(&mut self.navigation, cx),
            DialogOutcome::GoTo(date) => self.go_to_day(date, cx),
        }
    }

    /// Selects another day, focusing From of its first period.
    fn select_day(&mut self, date: Date) {
        self.navigation.select(date);
        self.viewport.reset_periods();
    }
}
