//! The port to Moco, the time-tracking service that a Moco sync books worked
//! time in.

use crate::domain::{ActivityWrite, SyncRange};

/// Identifies a request to Moco, so its result can be matched to it, or
/// ignored when no longer current.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RequestId(u64);

impl RequestId {
    /// Returns the ID after this one; IDs are never reused.
    pub fn next(self) -> Self {
        Self(self.0 + 1)
    }
}

/// Why a request to Moco failed, as a message for the user, e.g. that the
/// API key is invalid or the rate limit is reached. Adapters map their
/// transport's failures into it; the app shows the message as is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MocoError(pub String);

impl std::fmt::Display for MocoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Talks to Moco. Each request returns immediately; its result arrives
/// later as an [`crate::app::AppEvent`] tagged with the request's ID.
pub trait Moco {
    /// Requests the user's activities on the synced task from the first to
    /// the last day of `range`; they arrive as
    /// [`crate::app::AppEvent::BookedActivities`], or a [`MocoError`] if the
    /// request fails.
    fn fetch_booked_activities(&mut self, request: RequestId, range: SyncRange);

    /// Requests `writes`, one day's reconcile decision, in order; the
    /// outcome arrives as [`crate::app::AppEvent::DayWritten`], with a
    /// [`MocoError`] if a write fails. Writes after a failed one are not
    /// made.
    fn write_day(&mut self, request: RequestId, writes: Vec<ActivityWrite>);
}
