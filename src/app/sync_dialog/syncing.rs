//! The Sync dialog during a sync: writing its sync differences to Moco and
//! showing how each went.

use super::{Comparison, SyncDialog, SyncOutcome, SyncRun, WriteStatus};
use crate::{
    app::ports::{MocoError, RequestId},
    domain::ActivityWrite,
};

impl SyncDialog {
    /// Whether the dialog waits for Moco: comparing, or writing a day.
    pub fn is_waiting(&self) -> bool {
        matches!(self.comparison, Comparison::Comparing { .. })
            || self.sync.as_ref().is_some_and(SyncRun::is_writing)
    }

    /// Advances the spinner while comparing or syncing.
    pub fn tick(&mut self) {
        if let Comparison::Comparing { ticks, .. } = &mut self.comparison {
            *ticks += 1;
        }
        if let Some(sync) = &mut self.sync {
            sync.ticks += 1;
        }
    }

    /// Marks the next sync difference as written by `request` and returns
    /// its writes; `None` once none is left or without a sync.
    pub fn write_next_day(&mut self, request: RequestId) -> Option<Vec<ActivityWrite>> {
        self.sync.as_mut()?.write_next(request)
    }

    /// Records `result` for the day written by `request`. Returns whether
    /// it answered the current request, so the next day can be written.
    pub fn show_written(&mut self, request: RequestId, result: Result<(), MocoError>) -> bool {
        self.sync
            .as_mut()
            .is_some_and(|sync| sync.finish(request, result))
    }

    /// Returns the clock ticks since the sync started, to animate the
    /// spinner.
    pub fn sync_ticks(&self) -> usize {
        self.sync.as_ref().map_or(0, |sync| sync.ticks)
    }

    /// Returns the error to show in full below the table: why the
    /// comparison failed, or why the selected day's write failed.
    pub fn error(&self) -> Option<&MocoError> {
        match &self.comparison {
            Comparison::Failed(error) => Some(error),
            _ => match self.write_status(self.selected_row) {
                Some(WriteStatus::Failed(error)) => Some(error),
                _ => None,
            },
        }
    }

    /// Returns the write status of the compared day at `index`, once the
    /// sync started; `None` for an excluded day.
    pub fn write_status(&self, index: usize) -> Option<&WriteStatus> {
        self.sync.as_ref()?.status(index)
    }

    /// Starts syncing the compared sync differences.
    pub(super) fn start_sync(&mut self) -> SyncOutcome {
        if let Comparison::Compared(days) = &self.comparison {
            self.sync = Some(SyncRun::new(days, &self.booked));
        }
        self.fit_focus();
        SyncOutcome::Synchronize
    }
}
