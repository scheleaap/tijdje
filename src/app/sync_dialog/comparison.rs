//! Where the Sync dialog's comparison with Moco stands: waiting for Moco's
//! booked activities, compared, or failed.

use jiff::civil::Date;

use super::spinner::Spinner;
use crate::{
    app::ports::{MocoError, RequestId},
    domain::{BookedActivity, ComparedDay, SyncRange, Timesheet, compare_with_moco},
};

/// A request for the activities Moco booked in a sync range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::app) struct ComparisonRequest {
    /// The ID that the answer comes with.
    pub request: RequestId,
    /// The days to fetch the booked activities of.
    pub range: SyncRange,
}

/// Where the comparison with Moco stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::app) enum Comparison {
    /// Waiting for Moco's answer to `request`.
    Comparing {
        /// The request Moco has yet to answer.
        request: ComparisonRequest,
        /// Shows that the comparison runs.
        spinner: Spinner,
    },
    /// Moco answered.
    Compared {
        /// The days that need attention: sync differences and excluded days.
        days: Vec<ComparedDay>,
        /// The activities Moco booked in the compared range, which a sync
        /// reconciles.
        booked: Vec<BookedActivity>,
    },
    /// Moco could not be asked, for the reason given.
    Failed(MocoError),
}

impl Comparison {
    /// Starts comparing `range` with Moco as `request`.
    pub fn start(request: RequestId, range: SyncRange) -> Self {
        Self::Comparing {
            request: ComparisonRequest { request, range },
            spinner: Spinner::default(),
        }
    }

    /// Returns the request Moco has yet to answer, if any.
    pub fn request(&self) -> Option<ComparisonRequest> {
        match self {
            Self::Comparing { request, .. } => Some(*request),
            Self::Compared { .. } | Self::Failed(_) => None,
        }
    }

    /// Compares `timesheet` with the `activities` Moco booked, or keeps why
    /// fetching them failed, if they answer the current `answered` request;
    /// otherwise ignores them.
    pub fn receive(
        &mut self,
        answered: RequestId,
        activities: Result<&[BookedActivity], &MocoError>,
        timesheet: &Timesheet,
        today: Date,
    ) {
        if let Some(ComparisonRequest { request, range }) = self.request()
            && request == answered
        {
            *self = match activities {
                Ok(activities) => Self::Compared {
                    days: compare_with_moco(timesheet, range, activities, today),
                    booked: activities.to_vec(),
                },
                Err(error) => Self::Failed(error.clone()),
            };
        }
    }

    /// Advances the spinner while comparing.
    pub fn tick(&mut self) {
        if let Self::Comparing { spinner, .. } = self {
            spinner.tick();
        }
    }

    /// Returns the compared days that need attention; none while comparing
    /// or after a failed comparison.
    pub fn days(&self) -> &[ComparedDay] {
        match self {
            Self::Compared { days, .. } => days,
            Self::Comparing { .. } | Self::Failed(_) => &[],
        }
    }

    /// Returns whether the comparison found at least one sync difference.
    pub fn has_sync_differences(&self) -> bool {
        self.days().iter().any(ComparedDay::is_sync_difference)
    }

    /// Returns why the comparison failed, if it did.
    pub fn error(&self) -> Option<&MocoError> {
        match self {
            Self::Failed(error) => Some(error),
            Self::Comparing { .. } | Self::Compared { .. } => None,
        }
    }
}
