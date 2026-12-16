//! A sync of the Sync dialog: writing its sync differences to Moco one day
//! at a time, so stopping after the current day is well-defined.

use super::spinner::Spinner;
use crate::{
    app::ports::{MocoError, RequestId},
    domain::{ActivityWrite, BookedActivity, ComparedDay, DayComparison, reconcile},
};

/// Where the write of a sync difference stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::app) enum WriteStatus {
    /// Not written yet; the writes make Moco match.
    Pending(Vec<ActivityWrite>),
    /// Waiting for Moco's answer to the request.
    Writing(RequestId),
    /// Moco matches Tijdje for the day.
    Written,
    /// Moco refused or failed; it is not retried.
    Failed(MocoError),
}

/// The progress of a sync: a status per compared day, `None` for an
/// excluded day, which is never written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct SyncRun {
    statuses: Vec<Option<WriteStatus>>,
    /// Whether the sync was stopped: no further day is written.
    stopped: bool,
    /// Shows that a day is being written.
    spinner: Spinner,
}

impl SyncRun {
    /// Prepares a sync of the sync differences in `days` against the
    /// `booked` activities they were compared with.
    pub fn new(days: &[ComparedDay], booked: &[BookedActivity]) -> Self {
        let statuses = days
            .iter()
            .map(|day| match day.comparison {
                DayComparison::Differs { worked, .. } => {
                    Some(WriteStatus::Pending(reconcile(day.date, worked, booked)))
                }
                DayComparison::Excluded { .. } => None,
            })
            .collect();
        Self {
            statuses,
            stopped: false,
            spinner: Spinner::default(),
        }
    }

    /// Returns the status of the compared day at `index`; `None` for an
    /// excluded day.
    pub fn status(&self, index: usize) -> Option<&WriteStatus> {
        self.statuses.get(index).and_then(Option::as_ref)
    }

    /// Returns the spinner of the day being written.
    pub fn spinner(&self) -> Spinner {
        self.spinner
    }

    /// Advances the spinner.
    pub fn tick(&mut self) {
        self.spinner.tick();
    }

    /// Stops the sync: the day being written finishes, but no further day
    /// is written.
    pub fn stop(&mut self) {
        self.stopped = true;
    }

    /// Marks the next pending day as written by `request` and returns its
    /// writes; `None` once no day is pending or the sync was stopped.
    pub fn write_next(&mut self, request: RequestId) -> Option<Vec<ActivityWrite>> {
        let stopped = self.stopped;
        let next = self
            .statuses
            .iter_mut()
            .flatten()
            .find(|status| !stopped && matches!(status, WriteStatus::Pending(_)))?;
        match std::mem::replace(next, WriteStatus::Writing(request)) {
            WriteStatus::Pending(writes) => Some(writes),
            _ => unreachable!("only a pending day is found"),
        }
    }

    /// Records `result` for the day written by `request`. Returns whether
    /// it was current; a result of any other request is ignored.
    pub fn finish(&mut self, request: RequestId, result: Result<(), MocoError>) -> bool {
        let day = self
            .statuses
            .iter_mut()
            .flatten()
            .find(|status| **status == WriteStatus::Writing(request));
        day.map(|status| {
            *status = result.map_or_else(WriteStatus::Failed, |()| WriteStatus::Written);
        })
        .is_some()
    }

    /// Returns whether a day is being written.
    pub fn is_writing(&self) -> bool {
        self.statuses
            .iter()
            .flatten()
            .any(|status| matches!(status, WriteStatus::Writing(_)))
    }

    /// Returns whether the sync is over: every sync difference has been
    /// written or failed, or the sync was stopped and no day is being
    /// written.
    pub fn is_done(&self) -> bool {
        let finished =
            |status: &WriteStatus| matches!(status, WriteStatus::Written | WriteStatus::Failed(_));
        !self.is_writing() && (self.stopped || self.statuses.iter().flatten().all(finished))
    }
}
