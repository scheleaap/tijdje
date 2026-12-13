//! The document with its session bookkeeping: every accepted change is
//! recorded for undo, counts as unsaved and marks its day as changed.

use std::collections::HashSet;

use jiff::civil::Date;

use super::edits::Edits;
use crate::domain::{Day, Timesheet};

/// The contents of the open file, with undo/redo and what changed in this
/// session.
pub(super) struct Document {
    timesheet: Timesheet,
    /// Accepted changes of the whole session, with undo and redo.
    edits: Edits,
    /// Days changed in this session; only these are checked when leaving them.
    changed_days: HashSet<Date>,
    /// Whether the document has changes that aren't saved yet.
    has_unsaved_changes: bool,
}

impl Document {
    /// Opens `timesheet` without changes, undo history or unsaved changes.
    pub(super) fn new(timesheet: Timesheet) -> Self {
        Self {
            timesheet,
            edits: Edits::default(),
            changed_days: HashSet::new(),
            has_unsaved_changes: false,
        }
    }

    /// Returns the timesheet with all accepted changes.
    pub(super) fn timesheet(&self) -> &Timesheet {
        &self.timesheet
    }

    /// Changes the day at `date` as an accepted change (see `Edits::edit`);
    /// when something did change, it is unsaved and its day marked changed.
    pub(super) fn edit_day<R>(&mut self, date: Date, edit: impl FnOnce(&mut Day) -> R) -> R {
        let (result, changed) = self.edits.edit(&mut self.timesheet, date, edit);
        if changed {
            self.mark_changed(date);
        }
        result
    }

    /// Undoes the last change; returns its date, or `None` if there is
    /// nothing to undo.
    pub(super) fn undo(&mut self) -> Option<Date> {
        let date = self.edits.undo(&mut self.timesheet)?;
        self.mark_changed(date);
        Some(date)
    }

    /// Redoes the last undone change; returns its date, or `None` if there
    /// is nothing to redo.
    pub(super) fn redo(&mut self) -> Option<Date> {
        let date = self.edits.redo(&mut self.timesheet)?;
        self.mark_changed(date);
        Some(date)
    }

    /// Returns whether the day at `date` was changed in this session.
    pub(super) fn was_changed(&self, date: Date) -> bool {
        self.changed_days.contains(&date)
    }

    /// Returns whether the document has changes that aren't saved yet.
    pub(super) fn has_unsaved_changes(&self) -> bool {
        self.has_unsaved_changes
    }

    /// Records that the timesheet was just saved.
    pub(super) fn mark_saved(&mut self) {
        self.has_unsaved_changes = false;
    }

    /// Sorts the day at `date` and removes its empty periods; not an undo
    /// step and not an unsaved change. See `Periods::normalize`.
    pub(super) fn tidy_day(&mut self, date: Date) -> Vec<Option<usize>> {
        self.timesheet.day_mut(date).periods.normalize()
    }

    /// Tidies every day; not an undo step and not an unsaved change. See
    /// `Timesheet::tidy_all_days`.
    pub(super) fn tidy_all_days(&mut self, selected: Date) -> Vec<Option<usize>> {
        self.timesheet.tidy_all_days(selected)
    }

    fn mark_changed(&mut self, date: Date) {
        self.has_unsaved_changes = true;
        self.changed_days.insert(date);
    }
}
