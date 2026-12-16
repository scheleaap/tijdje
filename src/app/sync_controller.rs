//! The Sync controller: the Sync dialog while it is open, the `Moco` port its
//! requests go to and the IDs that match Moco's answers to its requests.
//! `App` routes keys, ticks and Moco's answers to it and carries out what it
//! asks for.

use std::path::{Path, PathBuf};

use jiff::civil::Date;
use ratatui::crossterm::event::KeyEvent;

use super::{
    AppEvent, TickRate,
    ports::{Moco, RequestId},
    sync_dialog::{ComparisonRequest, SyncDialog, SyncOutcome},
};
use crate::domain::Timesheet;

/// What `App` must do after the Sync controller opened or handled a key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum SyncEffect {
    /// Nothing.
    None,
    /// Show this notification.
    Notify(String),
    /// Select this day in the day list.
    GoTo(Date),
}

#[derive(Default)]
pub(super) struct SyncController {
    /// Where requests to Moco go; without it, the Sync dialog does not open.
    moco: Option<Box<dyn Moco>>,
    /// The ID of the latest request to Moco.
    last_request: RequestId,
    /// The Sync dialog, while it is open.
    dialog: Option<SyncDialog>,
    /// The config file the Moco credentials come from, for F5 to name
    /// without them.
    config_path: Option<PathBuf>,
}

impl SyncController {
    /// Sends requests to Moco to `moco`.
    pub fn set_moco(&mut self, moco: Box<dyn Moco>) {
        self.moco = Some(moco);
    }

    /// Names `path` as where the Moco credentials come from.
    pub fn set_config_path(&mut self, path: &Path) {
        self.config_path = Some(path.to_owned());
    }

    /// Returns the Sync dialog, if it is open.
    pub fn dialog(&self) -> Option<&SyncDialog> {
        self.dialog.as_ref()
    }

    /// Whether the Sync dialog is open, and so has the keyboard.
    pub fn is_open(&self) -> bool {
        self.dialog.is_some()
    }

    /// Returns how often ticks must come: fast while a spinner animates.
    pub fn tick_rate(&self) -> TickRate {
        if self.dialog.as_ref().is_some_and(SyncDialog::is_waiting) {
            TickRate::Fast
        } else {
            TickRate::Slow
        }
    }

    /// Opens the Sync dialog on `selected` and starts comparing, or asks to
    /// say which credentials it needs without a `Moco`.
    pub fn open(&mut self, selected: Date) -> SyncEffect {
        if self.moco.is_none() {
            return SyncEffect::Notify(self.missing_credentials_notice());
        }
        let request = self.next_request();
        self.dialog = Some(SyncDialog::new(selected, request));
        self.request_booked_activities();
        SyncEffect::None
    }

    /// What F5 shows instead of the Sync dialog without Moco credentials.
    fn missing_credentials_notice(&self) -> String {
        let place = self.config_path.as_ref().map_or_else(
            || "the config file".to_owned(),
            |path| path.display().to_string(),
        );
        format!("Moco sync needs moco.account and moco.api_key in {place}")
    }

    /// Hands `key` to the Sync dialog and carries out what it asks for.
    pub fn handle_key(&mut self, key: KeyEvent) -> SyncEffect {
        let Some(dialog) = &mut self.dialog else {
            return SyncEffect::None;
        };
        match dialog.handle_key(key) {
            SyncOutcome::StayOpen => {}
            SyncOutcome::Compare => {
                let request = self.next_request();
                if let Some(dialog) = &mut self.dialog {
                    dialog.start_comparison(request);
                }
                self.request_booked_activities();
            }
            SyncOutcome::Synchronize => self.write_next_day(),
            SyncOutcome::Close => self.dialog = None,
            SyncOutcome::GoTo(date) => {
                self.dialog = None;
                return SyncEffect::GoTo(date);
            }
        }
        SyncEffect::None
    }

    /// Handles an event other than a key: a tick animates the spinner,
    /// booked activities are compared with `timesheet` as of `today`, and a
    /// written day leads to writing the next one. Without an open Sync
    /// dialog, events are ignored.
    pub fn handle_event(&mut self, event: AppEvent, timesheet: &Timesheet, today: Date) {
        let Some(dialog) = &mut self.dialog else {
            return;
        };
        match event {
            AppEvent::Tick => dialog.tick(),
            AppEvent::BookedActivities {
                request,
                activities,
            } => dialog.compare_with_booked(request, activities.as_deref(), timesheet, today),
            AppEvent::DayWritten { request, result } => {
                if dialog.record_written(request, result) {
                    self.write_next_day();
                }
            }
            AppEvent::Key(_) | AppEvent::Resize => {}
        }
    }

    /// Asks Moco to write the Sync dialog's next sync difference, if any is
    /// left.
    fn write_next_day(&mut self) {
        let request = self.next_request();
        let writes = self
            .dialog
            .as_mut()
            .and_then(|dialog| dialog.write_next_day(request));
        if let (Some(writes), Some(moco)) = (writes, &mut self.moco) {
            moco.write_day(request, writes);
        }
    }

    /// Asks Moco for the activities booked in the sync range the Sync dialog
    /// is comparing, if it is.
    fn request_booked_activities(&mut self) {
        let comparison = self
            .dialog
            .as_ref()
            .and_then(SyncDialog::comparison_request);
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
