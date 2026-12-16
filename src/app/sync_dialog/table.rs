//! The Sync dialog's table of compared days: its selected row and how far
//! it is scrolled.

use std::ops::Range;

/// The number of day rows the table shows at once, below its column
/// headers.
pub(in crate::app) const SHOWN_DAY_ROWS: usize = 8;

/// The selected row of the table and its scroll position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct DayTable {
    /// The index of the selected day row.
    selected: usize,
    /// The index of the topmost day row shown; the table scrolls to keep
    /// the selected row among the [`SHOWN_DAY_ROWS`] from here.
    first_shown: usize,
}

impl DayTable {
    /// Returns the index of the selected day row.
    pub fn selected(self) -> usize {
        self.selected
    }

    /// Selects the day row `steps` rows from the selected one, stopping at
    /// the first and the last of `rows`, and scrolls to keep it in view.
    pub fn select(&mut self, steps: isize, rows: usize) {
        self.selected = self
            .selected
            .saturating_add_signed(steps)
            .min(rows.saturating_sub(1));
        self.first_shown = self.first_shown.clamp(
            (self.selected + 1).saturating_sub(SHOWN_DAY_ROWS),
            self.selected,
        );
    }

    /// Returns the indexes of the day rows in view, of `rows` in all. When
    /// fewer than [`SHOWN_DAY_ROWS`] fit, at most `limit` of them, still with
    /// the selected row.
    pub fn shown(self, rows: usize, limit: usize) -> Range<usize> {
        let end = (self.first_shown + SHOWN_DAY_ROWS).min(rows);
        let start = self
            .first_shown
            .max((self.selected + 1).saturating_sub(limit))
            .min(end);
        start..(start + limit).min(end)
    }
}
