//! The App's side of a Moco sync: opening the Sync dialog, carrying out
//! what it asks for, sending its requests to Moco and handing it their
//! results.

use super::{App, MISSING_MOCO_CREDENTIALS, Outcome, Overlay, SyncDialog, SyncOutcome};
use crate::{
    app::{
        ports::{MocoError, RequestId},
        sync_dialog::ComparisonRequest,
    },
    domain::BookedActivity,
};

impl Overlay {
    /// Returns the Sync dialog, if it is open.
    pub(super) fn sync(&self) -> Option<&SyncDialog> {
        match self {
            Self::Sync(sync) => Some(sync),
            Self::None | Self::Dialog(_) | Self::Help(_) => None,
        }
    }

    /// Returns the Sync dialog to change, if it is open.
    pub(super) fn sync_mut(&mut self) -> Option<&mut SyncDialog> {
        match self {
            Self::Sync(sync) => Some(sync),
            Self::None | Self::Dialog(_) | Self::Help(_) => None,
        }
    }
}

impl App {
    /// Opens the Sync dialog, or says which credentials it needs without a
    /// `Moco`, which only exists with them. Returns `Outcome::Continue`.
    pub(super) fn open_sync_dialog(&mut self) -> Outcome {
        if self.moco.is_some() {
            let request = self.next_request();
            self.overlay = Overlay::Sync(SyncDialog::new(self.selected_day(), request));
            self.request_booked_activities();
        } else {
            self.notification.show(MISSING_MOCO_CREDENTIALS);
        }
        Outcome::Continue
    }

    /// Carries out what the Sync dialog asks for after a key.
    pub(super) fn carry_out_sync(&mut self, outcome: SyncOutcome) {
        match outcome {
            SyncOutcome::StayOpen => {}
            SyncOutcome::Compare => {
                let request = self.next_request();
                if let Some(sync) = self.overlay.sync_mut() {
                    sync.start_comparison(request);
                }
                self.request_booked_activities();
            }
            SyncOutcome::Synchronize => self.write_next_day(),
            SyncOutcome::Close => self.overlay = Overlay::None,
            SyncOutcome::GoTo(date) => {
                self.overlay = Overlay::None;
                let (tracking, mut cx) = self.tracking_with_context();
                tracking.go_to_day(date, &mut cx);
            }
        }
    }

    /// Hands the `activities` booked in Moco, or why fetching them failed,
    /// the answer to `request`, to the Sync dialog.
    pub(super) fn receive_booked(
        &mut self,
        request: RequestId,
        activities: Result<&[BookedActivity], &MocoError>,
    ) {
        if let Some(sync) = self.overlay.sync_mut() {
            sync.compare_with_booked(request, activities, self.doc.timesheet(), self.today);
        }
    }

    /// Hands the `result` of writing a day, the answer to `request`, to the
    /// Sync dialog, and writes the next day if it was current.
    pub(super) fn receive_written(&mut self, request: RequestId, result: Result<(), MocoError>) {
        let current = self
            .overlay
            .sync_mut()
            .is_some_and(|sync| sync.record_written(request, result));
        if current {
            self.write_next_day();
        }
    }

    /// Asks Moco to write the Sync dialog's next sync difference, if any is
    /// left.
    fn write_next_day(&mut self) {
        let request = self.next_request();
        let writes = self
            .overlay
            .sync_mut()
            .and_then(|sync| sync.write_next_day(request));
        if let (Some(writes), Some(moco)) = (writes, &mut self.moco) {
            moco.write_day(request, writes);
        }
    }

    /// Asks Moco for the activities booked in the sync range the Sync dialog
    /// is comparing, if it is.
    fn request_booked_activities(&mut self) {
        let comparison = self.overlay.sync().and_then(SyncDialog::comparison_request);
        if let (Some(ComparisonRequest { request, range }), Some(moco)) =
            (comparison, &mut self.moco)
        {
            moco.fetch_booked_activities(request, range);
        }
    }

    /// Returns a new ID for a request to Moco.
    fn next_request(&mut self) -> RequestId {
        self.last_request = self.last_request.next();
        self.last_request
    }
}
