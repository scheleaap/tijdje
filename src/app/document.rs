//! The document: the contents of the timesheet file, what is saved and
//! loaded.

use jiff::civil::Date;

use crate::domain::Timesheet;

/// The contents of the timesheet file.
pub(super) struct Document {
    timesheet: Timesheet,
}

impl Document {
    /// Holds `timesheet` as the document's contents.
    pub(super) fn new(timesheet: Timesheet) -> Self {
        Self { timesheet }
    }

    /// Returns the timesheet.
    pub(super) fn timesheet(&self) -> &Timesheet {
        &self.timesheet
    }

    /// Returns the timesheet for changing it.
    pub(super) fn timesheet_mut(&mut self) -> &mut Timesheet {
        &mut self.timesheet
    }

    /// Sorts the day at `date` and removes its empty periods. See
    /// `Periods::normalize`.
    pub(super) fn tidy_day(&mut self, date: Date) -> Vec<Option<usize>> {
        self.timesheet.day_mut(date).periods.normalize()
    }

    /// Tidies every day. See `Timesheet::tidy_all_days`.
    pub(super) fn tidy_all_days(&mut self, selected: Date) -> Vec<Option<usize>> {
        self.timesheet.tidy_all_days(selected)
    }
}
