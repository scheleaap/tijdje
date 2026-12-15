//! The App's side of a Moco sync: opening the Sync dialog, sending its
//! requests to Moco and handing it their results.

use super::{App, MISSING_MOCO_CREDENTIALS, Outcome, Overlay, SyncDialog};
use crate::{
    domain::BookedActivity,
    moco::{MocoError, RequestId},
};

impl App {
    /// Runs `f` on the Sync dialog, if it is open.
    pub(super) fn with_sync_dialog(&mut self, f: impl FnOnce(&mut SyncDialog)) {
        if let Overlay::Sync(sync) = &mut self.overlay {
            f(sync);
        }
    }

    /// Hands the `activities` booked in Moco, or why fetching them failed,
    /// the answer to `request`, to the Sync dialog.
    pub(super) fn show_booked(
        &mut self,
        request: RequestId,
        activities: Result<&[BookedActivity], &MocoError>,
    ) {
        let (timesheet, today) = (self.doc.timesheet(), self.today);
        if let Overlay::Sync(sync) = &mut self.overlay {
            sync.show_booked(request, activities, timesheet, today);
        }
    }

    /// Hands the `result` of writing a day, the answer to `request`, to the
    /// Sync dialog, and writes the next day if it was current.
    pub(super) fn show_written(&mut self, request: RequestId, result: Result<(), MocoError>) {
        if let Overlay::Sync(sync) = &mut self.overlay
            && sync.show_written(request, result)
        {
            self.write_next_day();
        }
    }

    /// Asks Moco to write the Sync dialog's next sync difference, if any is
    /// left.
    pub(super) fn write_next_day(&mut self) {
        let request = self.last_request.next();
        if let Overlay::Sync(sync) = &mut self.overlay
            && let Some(writes) = sync.write_next_day(request)
        {
            self.last_request = request;
            if let Some(moco) = &mut self.moco {
                moco.write_day(request, writes);
            }
        }
    }

    /// Opens the Sync dialog, or says which credentials it needs if any is
    /// missing. Returns `Outcome::Continue`.
    pub(super) fn open_sync_dialog(&mut self) -> Outcome {
        if self.moco_credentials.is_none() {
            self.notification.show(MISSING_MOCO_CREDENTIALS);
            return Outcome::Continue;
        }
        self.last_request = self.last_request.next();
        self.overlay = Overlay::Sync(SyncDialog::new(self.selected_day(), self.last_request));
        self.request_booked_activities();
        Outcome::Continue
    }

    /// Asks Moco for the activities booked in the sync range the Sync dialog
    /// is comparing, if it is.
    pub(super) fn request_booked_activities(&mut self) {
        if let (Overlay::Sync(sync), Some(moco)) = (&self.overlay, &mut self.moco)
            && let Some((request, range)) = sync.comparing()
        {
            moco.fetch_booked_activities(request, range);
        }
    }
}
