//! What the Sync dialog shows: the range, the table's rows in view, the
//! error to show in full and the buttons.

use super::{Comparison, Spinner, SyncDialog, SyncFocus, WriteStatus};
use crate::{
    app::{
        dialog::{ButtonState, ShownButton},
        ports::MocoError,
        radio_group::RadioGroup,
    },
    domain::{ComparedDay, SyncRangeKind},
};

/// A day row of the table in view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::app) struct ShownDayRow<'a> {
    /// The compared day the row shows.
    pub day: &'a ComparedDay,
    /// Whether the row is selected while the table has focus.
    pub focused: bool,
    /// How writing the day went, once the sync started; `None` for an
    /// excluded day or before the sync.
    pub status: Option<&'a WriteStatus>,
}

impl SyncDialog {
    /// Returns the radio group of sync ranges.
    pub fn range_group(&self) -> &RadioGroup<SyncRangeKind> {
        self.range.group()
    }

    /// Returns whether the radio group has focus.
    pub fn range_focused(&self) -> bool {
        self.focus == SyncFocus::Range
    }

    /// Returns where the comparison with Moco stands.
    pub fn comparison(&self) -> &Comparison {
        &self.comparison
    }

    /// Returns the day rows the table shows, at most `limit` of them, as on
    /// a small terminal, scrolled to keep the selected row in view; none
    /// while comparing.
    pub fn shown_day_rows(&self, limit: usize) -> Vec<ShownDayRow<'_>> {
        let days = self.day_rows();
        let focused_row = (self.focus == SyncFocus::Table).then_some(self.table.selected());
        self.table
            .shown(days.len(), limit)
            .map(|index| ShownDayRow {
                day: &days[index],
                focused: focused_row == Some(index),
                status: self.write_status(index),
            })
            .collect()
    }

    /// Returns the spinner of the day being written.
    pub fn sync_spinner(&self) -> Spinner {
        self.sync
            .as_ref()
            .map(|sync| sync.spinner())
            .unwrap_or_default()
    }

    /// Returns the error to show in full below the table: why the
    /// comparison failed, or why the selected day's write failed.
    pub fn error(&self) -> Option<&MocoError> {
        self.comparison
            .error()
            .or_else(|| match self.write_status(self.table.selected()) {
                Some(WriteStatus::Failed(error)) => Some(error),
                _ => None,
            })
    }

    /// Returns the buttons in screen order, each with how it shows.
    pub fn buttons(&self) -> Vec<ShownButton> {
        self.button_slots()
            .into_iter()
            .map(|slot| {
                let state = if !self.is_enabled(slot.button) {
                    ButtonState::Disabled
                } else if self.focus == SyncFocus::Button(slot.button) {
                    ButtonState::Selected
                } else {
                    ButtonState::Normal
                };
                ShownButton {
                    label: slot.label,
                    state,
                }
            })
            .collect()
    }

    /// Returns the write status of the compared day at `index`, once the
    /// sync started; `None` for an excluded day.
    fn write_status(&self, index: usize) -> Option<&WriteStatus> {
        self.sync.as_ref()?.status(index)
    }
}
