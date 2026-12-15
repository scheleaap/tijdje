//! Access to Moco, the time-tracking service that a Moco sync books worked
//! time in.

pub mod http;

use crate::domain::{ActivityWrite, SyncRange};

/// What Tijdje needs to reach a Moco account: from the environment
/// variables `TIJDJE_MOCO_ACCOUNT` and `TIJDJE_MOCO_API_KEY`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MocoCredentials {
    /// The account's subdomain, as in `{account}.mocoapp.com`.
    pub account: String,
    /// The user's API key.
    pub api_key: String,
}

/// The Moco project that worked time on [`crate::domain::SYNCED_PROJECT`] is
/// booked on.
pub const MOCO_PROJECT_ID: u64 = 949_153_338;

/// The task of [`MOCO_PROJECT_ID`] that worked time is booked on.
pub const MOCO_TASK_ID: u64 = 38_277_351;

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
/// later as an [`crate::events::AppEvent`] tagged with the request's ID.
pub trait Moco {
    /// Requests the user's activities on [`MOCO_PROJECT_ID`]'s task
    /// [`MOCO_TASK_ID`] from the first to the last day of `range`; they
    /// arrive as [`crate::events::AppEvent::BookedActivities`], or a
    /// [`MocoError`] if the request fails.
    fn fetch_booked_activities(&mut self, request: RequestId, range: SyncRange);

    /// Requests `writes`, one day's reconcile decision, in order; the
    /// outcome arrives as [`crate::events::AppEvent::DayWritten`], with a
    /// [`MocoError`] if a write fails. Writes after a failed one are not
    /// made.
    fn write_day(&mut self, request: RequestId, writes: Vec<ActivityWrite>);
}
