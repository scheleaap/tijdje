//! Accepted changes to days, with undo and redo: one step per accepted change.

use jiff::civil::Date;

use crate::domain::{Day, Timesheet};

/// One accepted change: the day before and after it.
#[derive(Debug, Clone)]
struct Change {
    date: Date,
    before: Day,
    after: Day,
}

/// The accepted changes of the whole session, across all days.
#[derive(Debug, Default)]
pub struct Edits {
    undo: Vec<Change>,
    redo: Vec<Change>,
}

impl Edits {
    /// Runs `edit` on the day at `date`, and records it as an accepted change
    /// if it changed something; changes that were undone can then no longer
    /// be redone. Returns `edit`'s result and whether the day changed.
    pub fn edit<R>(
        &mut self,
        timesheet: &mut Timesheet,
        date: Date,
        edit: impl FnOnce(&mut Day) -> R,
    ) -> (R, bool) {
        let day = timesheet.day_mut(date);
        let before = day.clone();
        let result = edit(day);
        let changed = *day != before;
        if changed {
            let after = day.clone();
            self.undo.push(Change {
                date,
                before,
                after,
            });
            self.redo.clear();
        }
        (result, changed)
    }

    /// Puts back the day before the last change; it can be redone afterwards.
    /// Returns the date restored, or `None` if there is nothing to undo.
    pub fn undo(&mut self, timesheet: &mut Timesheet) -> Option<Date> {
        let change = move_last(&mut self.undo, &mut self.redo)?;
        timesheet.set_day(change.date, change.before.clone());
        Some(change.date)
    }

    /// Puts back the day after the last undone change; it can be undone again
    /// afterwards. Returns the date restored, or `None` if there is nothing
    /// to redo.
    pub fn redo(&mut self, timesheet: &mut Timesheet) -> Option<Date> {
        let change = move_last(&mut self.redo, &mut self.undo)?;
        timesheet.set_day(change.date, change.after.clone());
        Some(change.date)
    }
}

/// Moves the last change of `from` to `to` and returns it.
fn move_last<'a>(from: &mut Vec<Change>, to: &'a mut Vec<Change>) -> Option<&'a Change> {
    to.push(from.pop()?);
    to.last()
}
