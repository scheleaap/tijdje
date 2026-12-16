//! Checking all days before saving or quitting, together with saving and
//! quitting. The checks themselves live in the domain.

use std::path::PathBuf;

use jiff::civil::Date;

use super::{
    dialog::{Anyway, Dialog, FlowAction},
    session::Session,
};
use crate::{
    domain::{ConsistencyProblem, InconsistentDay, calendar},
    store::{self, Backup, FileSystem, Fingerprint, Overwrite, SaveError},
};

/// Where the timesheet is loaded from and saved to.
pub struct Storage {
    pub fs: Box<dyn FileSystem>,
    pub path: PathBuf,
    /// The file as last loaded or saved, to detect changes made outside the app.
    pub fingerprint: Fingerprint,
    /// Whether this session already kept the original file as a backup.
    pub backup_made: bool,
}

/// What `App` must do after a step of the flow.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FlowOutcome {
    Continue,
    Quit,
    /// Show this notification.
    Notify(String),
    /// Open this dialog.
    Ask(Dialog<FlowAction>),
    /// Select this day and show this problem.
    GoTo(Date, ConsistencyProblem),
}

/// Decides when to check days, and saves.
pub struct CheckFlow {
    storage: Storage,
    /// Set when "Save" was chosen in the "Save before quitting?" dialog.
    quit_after_saving: bool,
    /// The day named in a consistency-check dialog, for "Go to day".
    inconsistent_day: Option<InconsistentDay>,
}

impl CheckFlow {
    /// Starts the flow with the file in `storage`, before any save.
    pub fn new(storage: Storage) -> Self {
        Self {
            storage,
            quit_after_saving: false,
            inconsistent_day: None,
        }
    }

    /// Saves once all days pass the consistency check (Ctrl+S). `App` tidies
    /// all days first.
    pub fn request_save(&mut self, session: &mut Session, today: Date) -> FlowOutcome {
        match self.check_all_days(session, today, Anyway::Save) {
            Some(dialog) => FlowOutcome::Ask(dialog),
            None => self.save(session, Overwrite::IfUnchanged),
        }
    }

    /// Quits once all days pass the consistency check (Ctrl+Q). `App` tidies
    /// all days first.
    pub fn request_quit(&mut self, session: &mut Session, today: Date) -> FlowOutcome {
        match self.check_all_days(session, today, Anyway::Quit) {
            Some(dialog) => FlowOutcome::Ask(dialog),
            None => self.quit(session),
        }
    }

    /// Carries out a dialog action of this flow.
    pub fn run_dialog_action(&mut self, action: FlowAction, session: &mut Session) -> FlowOutcome {
        match action {
            FlowAction::GoToDay => match self.inconsistent_day.take() {
                Some(inconsistent) => FlowOutcome::GoTo(inconsistent.date, inconsistent.problem),
                None => FlowOutcome::Continue,
            },
            FlowAction::SaveAnyway => self.save(session, Overwrite::IfUnchanged),
            FlowAction::QuitAnyway => self.quit(session),
            FlowAction::Save => {
                self.quit_after_saving = true;
                self.save(session, Overwrite::IfUnchanged)
            }
            FlowAction::DontSave => FlowOutcome::Quit,
            FlowAction::Overwrite => self.save(session, Overwrite::Always),
            FlowAction::Cancel => {
                self.quit_after_saving = false;
                FlowOutcome::Continue
            }
        }
    }

    /// Checks all days. For the earliest failing day, returns a dialog with
    /// `anyway` as the button that continues regardless; `None` if all days
    /// passed.
    fn check_all_days(
        &mut self,
        session: &Session,
        today: Date,
        anyway: Anyway,
    ) -> Option<Dialog<FlowAction>> {
        let inconsistent = session.timesheet().first_inconsistent_day(today)?;
        let question = format!(
            "{}: {}",
            calendar::format_dutch_short(inconsistent.date),
            inconsistent.problem.message
        );
        self.inconsistent_day = Some(inconsistent);
        Some(Dialog::inconsistent_day(question, anyway))
    }

    /// Quits, asking first whether to save unsaved changes.
    fn quit(&self, session: &Session) -> FlowOutcome {
        if session.has_unsaved_changes() {
            FlowOutcome::Ask(Dialog::save_before_quitting())
        } else {
            FlowOutcome::Quit
        }
    }

    /// Saves the timesheet. If the file changed on disk, asks whether to
    /// overwrite it, unless `overwrite` is `Always`. The first save of a
    /// session keeps the file as it was when the application started as a
    /// backup.
    fn save(&mut self, session: &mut Session, overwrite: Overwrite) -> FlowOutcome {
        let storage = &mut self.storage;
        let backup = if storage.backup_made {
            Backup::Skip
        } else {
            Backup::Create
        };
        match store::save(
            storage.fs.as_ref(),
            &storage.path,
            session.document().timesheet(),
            &storage.fingerprint,
            overwrite,
            backup,
        ) {
            Ok(fingerprint) => {
                storage.fingerprint = fingerprint;
                storage.backup_made = true;
                session.mark_saved();
                if self.quit_after_saving {
                    FlowOutcome::Quit
                } else {
                    FlowOutcome::Notify("Saved".to_owned())
                }
            }
            Err(SaveError::ChangedOnDisk) => FlowOutcome::Ask(Dialog::file_changed_on_disk()),
            Err(e @ SaveError::Io(_)) => {
                self.quit_after_saving = false;
                FlowOutcome::Notify(e.to_string())
            }
        }
    }
}
