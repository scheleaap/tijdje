//! Navigation on the Tracking screen: the selected day, and moving between
//! its periods and fields in the right panel.

use std::borrow::Cow;

use jiff::civil::Date;
use ratatui::crossterm::event::KeyCode;

use crate::app::{
    focus::{Direction, Field, FieldFocus, Focus},
    keys::Modifiers,
};
use crate::domain::{Day, ExtentKind, Timesheet};

/// The number of periods PgUp/PgDn move focus.
const PAGE_PERIODS: usize = 10;

/// The number of periods ↑/↓ move focus.
const ARROW_PERIODS: usize = 1;

/// The selected day, the focus in the right panel, and how both move. Every
/// move looks at the selected day as the right panel shows it (with at least
/// one period).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct FocusNavigation {
    selected: Date,
    focus: Focus,
}

impl FocusNavigation {
    /// Creates the navigation on `selected`, with focus on From of its first
    /// period.
    pub(super) fn new(selected: Date) -> Self {
        Self {
            selected,
            focus: Focus::START,
        }
    }

    /// Returns the selected day.
    pub(super) fn selected(&self) -> Date {
        self.selected
    }

    /// Returns the selected day as the right panel shows it: a day without periods
    /// shows one empty period, which only becomes a real period once
    /// something is filled in.
    pub(super) fn shown_day<'t>(&self, timesheet: &'t Timesheet) -> Cow<'t, Day> {
        timesheet.day(self.selected).as_shown()
    }

    /// Returns the focused field in the right panel.
    pub(super) fn focus(&self) -> Focus {
        self.focus
    }

    /// Moves focus to `focus`.
    pub(super) fn set_focus(&mut self, focus: Focus) {
        self.focus = focus;
    }

    /// Selects another day, focusing From of its first period.
    pub(super) fn select(&mut self, date: Date) {
        self.selected = date;
        self.focus = Focus::START;
    }

    /// Selects the day `date` that undo or redo just put back. On the same
    /// day, focus stays at the same position if that period exists, else
    /// moves to the same field of the last period; another day starts on
    /// From of its first period. Returns whether another day was selected.
    pub(super) fn restored(&mut self, date: Date, timesheet: &Timesheet) -> bool {
        if date == self.selected {
            let last_period = self.shown_day(timesheet).periods.len() - 1;
            if let Focus::Period(focus) = &mut self.focus {
                focus.period = focus.period.min(last_period);
            }
            false
        } else {
            self.select(date);
            true
        }
    }

    /// Handles a navigation key of the Tracking screen while not editing;
    /// returns whether `code` with `modifiers` is one.
    pub(super) fn handle_key(
        &mut self,
        code: KeyCode,
        modifiers: Modifiers,
        timesheet: &Timesheet,
    ) -> bool {
        let day = &self.shown_day(timesheet);
        if modifiers == Modifiers::CtrlShift && code == KeyCode::Enter {
            self.vertically(Direction::Backward, ARROW_PERIODS, day);
            return true;
        }
        if modifiers != Modifiers::None {
            return false;
        }
        match code {
            KeyCode::Left => self.within_period(Direction::Backward, day),
            KeyCode::Right => self.within_period(Direction::Forward, day),
            KeyCode::Up => self.vertically(Direction::Backward, ARROW_PERIODS, day),
            KeyCode::Down => self.down(day),
            KeyCode::PageUp => self.vertically(Direction::Backward, PAGE_PERIODS, day),
            KeyCode::PageDown => self.vertically(Direction::Forward, PAGE_PERIODS, day),
            KeyCode::Home => self.first_or_last_field(Field::FIRST),
            KeyCode::End => self.first_or_last_field(Field::LAST),
            KeyCode::Tab => self.tab(Direction::Forward, day),
            KeyCode::BackTab => self.tab(Direction::Backward, day),
            _ => return false,
        }
        true
    }

    /// Moves focus from From or To to the part-of-day field if the focused
    /// period has a part of day, and from the part-of-day field to From if
    /// it hasn't.
    pub(super) fn fit_to_period(&mut self, timesheet: &Timesheet) {
        if let Focus::Period(focus) = self.focus {
            let kind = extent_kind(&self.shown_day(timesheet), focus.period);
            let field = focus.field.in_period(kind);
            self.focus = Focus::Period(FieldFocus { field, ..focus });
        }
    }

    /// Keeps focus on the same period after the day was sorted. If that
    /// period was removed, focus moves to From of the first period. The day
    /// note keeps focus.
    pub(super) fn follow_moved_periods(&mut self, moved: &[Option<usize>]) {
        self.focus = match self.focus {
            Focus::DayNote => Focus::DayNote,
            Focus::Period(focus) => match moved.get(focus.period).copied().flatten() {
                Some(period) => Focus::Period(FieldFocus { period, ..focus }),
                None => Focus::START,
            },
        };
    }

    /// Returns whether a field of the last period has focus.
    pub(super) fn focuses_last_period(&self, timesheet: &Timesheet) -> bool {
        self.focuses_last_of(&self.shown_day(timesheet))
    }

    fn focuses_last_of(&self, day: &Day) -> bool {
        self.focus.period() == Some(day.periods.len() - 1)
    }

    /// Moves focus to the closest field in the row above (↑, Ctrl+Shift+Enter); from the
    /// day note, From of the last period.
    pub(super) fn up(&mut self, timesheet: &Timesheet) {
        let day = &self.shown_day(timesheet);
        self.vertically(Direction::Backward, ARROW_PERIODS, day);
    }

    /// Moves focus to the closest field in the row below (↓); from the last period, the day
    /// note, which only ↓ goes on to.
    fn down(&mut self, day: &Day) {
        if self.focuses_last_of(day) {
            self.focus = Focus::DayNote;
        } else {
            self.vertically(Direction::Forward, ARROW_PERIODS, day);
        }
    }

    /// Moves focus to the closest field in the row below, stopping at the last
    /// period (Ctrl+Enter outside the last period).
    pub(super) fn down_within_periods(&mut self, timesheet: &Timesheet) {
        let day = &self.shown_day(timesheet);
        self.vertically(Direction::Forward, ARROW_PERIODS, day);
    }

    /// Moves focus to the closest field `periods` rows above/below, stopping at the first
    /// and the last period; on the day note, moving down does nothing.
    /// Implied-break rows aren't focusable, so they are skipped. Every period
    /// row has the same fields in the same columns, so the closest field is
    /// the same field, except that the part-of-day field stands for both From
    /// and To; leaving it toward a from–to row lands on From (see
    /// `fit_to_period`). The day note is the row below the last period;
    /// above it, From is the closest field.
    fn vertically(&mut self, direction: Direction, periods: usize, day: &Day) {
        let day_note_row = day.periods.len();
        self.focus = match (direction, self.focus) {
            (Direction::Forward, Focus::DayNote) => Focus::DayNote,
            (Direction::Backward, Focus::DayNote) => Focus::Period(FieldFocus {
                period: day_note_row.saturating_sub(periods),
                field: Field::FIRST,
            }),
            (Direction::Backward, Focus::Period(focus)) => Focus::Period(FieldFocus {
                period: focus.period.saturating_sub(periods),
                ..focus
            }),
            (Direction::Forward, Focus::Period(focus)) => Focus::Period(FieldFocus {
                period: (focus.period + periods).min(day_note_row - 1),
                ..focus
            }),
        };
    }

    /// Moves focus to `field` of the focused period (Home/End), i.e. its first or last field
    /// (see `fit_to_period` for a part of day). The day note is alone in its
    /// row.
    fn first_or_last_field(&mut self, field: Field) {
        if let Focus::Period(focus) = self.focus {
            self.focus = Focus::Period(FieldFocus { field, ..focus });
        }
    }

    /// Moves focus to the previous/next field of the focused period (←/→), stopping at its
    /// first and last field. The day note is alone in its row.
    fn within_period(&mut self, direction: Direction, day: &Day) {
        if let Focus::Period(focus) = self.focus
            && let Some(field) = focus
                .field
                .neighbor(extent_kind(day, focus.period), direction)
        {
            self.focus = Focus::Period(FieldFocus { field, ..focus });
        }
    }

    /// Moves focus to the next/previous field (Tab/Shift+Tab), continuing in the next/previous
    /// period and wrapping around within the day. The day note comes last:
    /// after the last field of the last period, and before the first period.
    pub(super) fn in_tab_order(&mut self, direction: Direction, timesheet: &Timesheet) {
        let day = &self.shown_day(timesheet);
        self.tab(direction, day);
    }

    fn tab(&mut self, direction: Direction, day: &Day) {
        let last_period = day.periods.len() - 1;
        self.focus = match (direction, self.focus) {
            (Direction::Forward, Focus::DayNote) => Focus::START,
            (Direction::Backward, Focus::DayNote) => Focus::Period(FieldFocus {
                period: last_period,
                field: Field::LAST,
            }),
            (direction, Focus::Period(focus)) => {
                let kind = extent_kind(day, focus.period);
                match (direction, focus.field.neighbor(kind, direction)) {
                    (_, Some(field)) => Focus::Period(FieldFocus { field, ..focus }),
                    (Direction::Forward, None) if focus.period == last_period => Focus::DayNote,
                    (Direction::Forward, None) => Focus::Period(FieldFocus {
                        period: focus.period + 1,
                        field: Field::FIRST,
                    }),
                    (Direction::Backward, None) if focus.period == 0 => Focus::DayNote,
                    (Direction::Backward, None) => Focus::Period(FieldFocus {
                        period: focus.period - 1,
                        field: Field::LAST,
                    }),
                }
            }
        };
    }
}

/// Returns the extent kind of the period at `period` of `day`: from–to or part of day.
pub(super) fn extent_kind(day: &Day, period: usize) -> ExtentKind {
    day.periods
        .get(period)
        .map(|p| p.extent.kind())
        .unwrap_or_default()
}
