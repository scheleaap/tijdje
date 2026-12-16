//! The session: what happened to the document since it was opened. Every
//! accepted change is recorded for undo, counts as unsaved and marks its day
//! as changed.

use std::collections::HashSet;

use jiff::civil::Date;

use super::{document::Document, edits::Edits};
use crate::domain::{Day, Timesheet};

/// The open document, with undo/redo and what changed since it was opened.
pub(super) struct Session {
    document: Document,
    /// Accepted changes of the whole session, with undo and redo.
    edits: Edits,
    /// Days changed in this session; only these are checked when leaving them.
    changed_days: HashSet<Date>,
    /// Whether the document has changes that aren't saved yet.
    has_unsaved_changes: bool,
}

impl Session {
    /// Opens `document` without changes, undo history or unsaved changes.
    pub(super) fn new(document: Document) -> Self {
        Self {
            document,
            edits: Edits::default(),
            changed_days: HashSet::new(),
            has_unsaved_changes: false,
        }
    }

    /// Returns the document with all accepted changes.
    pub(super) fn document(&self) -> &Document {
        &self.document
    }

    /// Returns the document's timesheet with all accepted changes.
    pub(super) fn timesheet(&self) -> &Timesheet {
        self.document.timesheet()
    }

    /// Changes the day at `date` as an accepted change (see `Edits::edit`);
    /// when something did change, it is unsaved and its day marked changed.
    pub(super) fn edit_day<R>(&mut self, date: Date, edit: impl FnOnce(&mut Day) -> R) -> R {
        let (result, changed) = self.edits.edit(self.document.timesheet_mut(), date, edit);
        if changed {
            self.mark_changed(date);
        }
        result
    }

    /// Undoes the last change; returns its date, or `None` if there is
    /// nothing to undo.
    pub(super) fn undo(&mut self) -> Option<Date> {
        let date = self.edits.undo(self.document.timesheet_mut())?;
        self.mark_changed(date);
        Some(date)
    }

    /// Redoes the last undone change; returns its date, or `None` if there
    /// is nothing to redo.
    pub(super) fn redo(&mut self) -> Option<Date> {
        let date = self.edits.redo(self.document.timesheet_mut())?;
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

    /// Records that the document was just saved.
    pub(super) fn mark_saved(&mut self) {
        self.has_unsaved_changes = false;
    }

    /// Tidies the day at `date` (see `Document::tidy_day`); not an undo step
    /// and not an unsaved change.
    pub(super) fn tidy_day(&mut self, date: Date) -> Vec<Option<usize>> {
        self.document.tidy_day(date)
    }

    /// Tidies every day (see `Document::tidy_all_days`); not an undo step and
    /// not an unsaved change.
    pub(super) fn tidy_all_days(&mut self, selected: Date) -> Vec<Option<usize>> {
        self.document.tidy_all_days(selected)
    }

    fn mark_changed(&mut self, date: Date) {
        self.has_unsaved_changes = true;
        self.changed_days.insert(date);
    }
}
