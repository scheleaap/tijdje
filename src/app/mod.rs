//! Interactive application state and key handling. Drawing lives in `render`.

mod active_input;
mod check_flow;
mod dialog;
mod document;
mod edits;
mod field_clipboard;
mod focus;
mod help;
mod keys;
mod period_types;
mod radio_group;
mod render;
mod screen;
mod sync_dialog;
mod tracking;

use std::path::PathBuf;

use jiff::civil::Date;
use ratatui::crossterm::event::KeyEvent;

use check_flow::{CheckFlow, FlowOutcome, Storage};
use dialog::{Dialog, FlowAction};
use document::Document;
use field_clipboard::FieldClipboard;
pub use focus::{Field, FieldFocus, Focus};
use help::HelpWindow;
use keys::GlobalKey;
pub use period_types::NonWorkingType;
use screen::{Notification, ScreenContext, ScreenOutcome};
use sync_dialog::{SyncDialog, SyncOutcome};
use tracking::TrackingScreen;

use crate::{
    clipboard::Clipboard,
    clock::Clock,
    domain::{BookedActivity, Timesheet},
    events::{AppEvent, TickRate},
    moco::{Moco, MocoCredentials, MocoError, RequestId},
    store::{self, FileSystem, LoadError},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Continue,
    Quit,
}

/// What `App` has open over the Tracking screen: an app-wide dialog, the
/// Sync dialog or help. It has the keyboard; without one, the Tracking
/// screen has it.
enum Overlay {
    None,
    Dialog(Dialog<FlowAction>),
    Sync(SyncDialog),
    Help(HelpWindow),
}

/// What F5 shows instead of the Sync dialog without Moco credentials.
const MISSING_MOCO_CREDENTIALS: &str =
    "Moco sync needs TIJDJE_MOCO_ACCOUNT and TIJDJE_MOCO_API_KEY";

pub struct App {
    /// The contents of the open file, with undo/redo and what changed in this
    /// session.
    doc: Document,
    /// Checking all days before saving or quitting, saving and quitting.
    flow: CheckFlow,
    clipboard: FieldClipboard,
    /// How to reach Moco; without them, F5 says they're missing.
    moco_credentials: Option<MocoCredentials>,
    /// Where requests to Moco go; without it, they get no answer.
    moco: Option<Box<dyn Moco>>,
    /// The ID of the latest request to Moco.
    last_request: RequestId,
    /// Where today comes from; injected so tests can fake it.
    clock: Box<dyn Clock>,
    /// The clock's date as last read, so a frame or key press uses one date
    /// throughout; read again before each frame and each key press.
    today: Date,
    notification: Notification,
    overlay: Overlay,
    tracking: TrackingScreen,
}

impl App {
    /// Loads the timesheet at `path` and starts on the clock's today.
    pub fn open(
        fs: Box<dyn FileSystem>,
        path: PathBuf,
        clock: Box<dyn Clock>,
    ) -> Result<Self, LoadError> {
        let (timesheet, fingerprint) = store::load(fs.as_ref(), &path)?;
        Ok(Self::new(
            timesheet,
            Storage {
                fs,
                path,
                fingerprint,
                backup_made: false,
            },
            clock,
        ))
    }

    fn new(timesheet: Timesheet, storage: Storage, clock: Box<dyn Clock>) -> Self {
        let today = clock.today();
        let mut app = Self {
            doc: Document::new(timesheet),
            flow: CheckFlow::new(storage),
            clipboard: FieldClipboard::new(),
            moco_credentials: None,
            moco: None,
            last_request: RequestId::default(),
            clock,
            today,
            notification: Notification::default(),
            overlay: Overlay::None,
            tracking: TrackingScreen::new(today),
        };
        app.tracking.fit_focus_to_period(app.doc.timesheet());
        app
    }

    pub fn selected_day(&self) -> Date {
        self.tracking.selected_day()
    }

    pub fn focus(&self) -> Focus {
        self.tracking.focus()
    }

    pub fn is_editing(&self) -> bool {
        self.tracking.is_editing()
    }

    pub fn timesheet(&self) -> &Timesheet {
        self.doc.timesheet()
    }

    /// Whether the Help window is open over the Tracking screen.
    pub fn shows_help(&self) -> bool {
        matches!(self.overlay, Overlay::Help(_))
    }

    /// Uses `clipboard` for Ctrl+C/Ctrl+V; without one, they do nothing.
    pub fn set_clipboard(&mut self, clipboard: Box<dyn Clipboard>) {
        self.clipboard.set(clipboard);
    }

    /// Uses `credentials` to reach Moco; without them, F5 only says they're
    /// missing.
    pub fn set_moco_credentials(&mut self, credentials: MocoCredentials) {
        self.moco_credentials = Some(credentials);
    }

    /// Sends requests to Moco to `moco`.
    pub fn set_moco(&mut self, moco: Box<dyn Moco>) {
        self.moco = Some(moco);
    }

    /// Returns how often the event queue must tick: fast while a spinner
    /// animates.
    pub fn tick_rate(&self) -> TickRate {
        match &self.overlay {
            Overlay::Sync(sync) if sync.is_comparing() => TickRate::Fast,
            _ => TickRate::Slow,
        }
    }

    /// Reads today from the clock again, so balances, warnings and checks
    /// follow a date change; the selected day stays.
    pub fn refresh_today(&mut self) {
        self.today = self.clock.today();
    }

    pub fn has_unsaved_changes(&self) -> bool {
        self.doc.has_unsaved_changes()
    }

    /// Handles a key press. Afterwards, focus is on a field the focused
    /// period has: whatever the key changed, a part-of-day period has the
    /// part-of-day field instead of From and To.
    pub fn handle_key(&mut self, key: KeyEvent) -> Outcome {
        let outcome = self.dispatch_key(key);
        self.tracking.fit_focus_to_period(self.doc.timesheet());
        outcome
    }

    /// Handles an event from the event queue: a key as [`App::handle_key`]
    /// does; any other event reads today from the clock again, as a new
    /// frame follows it. A tick animates the Sync dialog's spinner, and
    /// booked activities go to the Sync dialog.
    pub fn handle_event(&mut self, event: AppEvent) -> Outcome {
        if let AppEvent::Key(key) = event {
            return self.handle_key(key);
        }
        self.refresh_today();
        match event {
            AppEvent::Tick => self.with_sync_dialog(SyncDialog::tick),
            AppEvent::BookedActivities {
                request,
                activities,
            } => self.show_booked(request, activities.as_deref()),
            AppEvent::Key(_) | AppEvent::Resize => {}
        }
        Outcome::Continue
    }

    /// Runs `f` on the Sync dialog, if it is open.
    fn with_sync_dialog(&mut self, f: impl FnOnce(&mut SyncDialog)) {
        if let Overlay::Sync(sync) = &mut self.overlay {
            f(sync);
        }
    }

    /// Hands the `activities` booked in Moco, or why fetching them failed,
    /// the answer to `request`, to the Sync dialog.
    fn show_booked(
        &mut self,
        request: RequestId,
        activities: Result<&[BookedActivity], &MocoError>,
    ) {
        let (timesheet, today) = (self.doc.timesheet(), self.today);
        if let Overlay::Sync(sync) = &mut self.overlay {
            sync.show_booked(request, activities, timesheet, today);
        }
    }

    /// Runs the steps every key needs, then hands the key to whoever has the
    /// keyboard: the overlay or else the Tracking screen.
    fn dispatch_key(&mut self, key: KeyEvent) -> Outcome {
        // The date may have changed while waiting for this key.
        self.refresh_today();
        self.notification.clear();
        self.tracking.clear_highlight();
        match &mut self.overlay {
            Overlay::Dialog(dialog) => match dialog.handle_key(key, FlowAction::Cancel) {
                Some(action) => self.run_dialog_action(action),
                None => Outcome::Continue,
            },
            Overlay::Sync(sync) => {
                match sync.handle_key(key) {
                    SyncOutcome::Open => {}
                    SyncOutcome::Compare => {
                        self.last_request = self.last_request.next();
                        sync.start_comparison(self.last_request);
                        self.request_booked_activities();
                    }
                    SyncOutcome::Close => self.overlay = Overlay::None,
                    SyncOutcome::GoTo(date) => {
                        self.overlay = Overlay::None;
                        let (tracking, mut cx) = self.tracking_with_context();
                        tracking.go_to_day(date, &mut cx);
                    }
                }
                Outcome::Continue
            }
            Overlay::Help(help) => {
                if help.handle_key(key) {
                    self.overlay = Overlay::None;
                }
                Outcome::Continue
            }
            Overlay::None => {
                let (tracking, mut cx) = self.tracking_with_context();
                let outcome = tracking.handle_key(key, &mut cx);
                self.carry_out_screen(outcome)
            }
        }
    }

    /// Returns the Tracking screen with the part of `App` it works in.
    fn tracking_with_context(&mut self) -> (&mut TrackingScreen, ScreenContext<'_>) {
        let cx = ScreenContext {
            doc: &mut self.doc,
            clipboard: &mut self.clipboard,
            today: self.today,
            notification: &mut self.notification,
        };
        (&mut self.tracking, cx)
    }

    /// Carries out what the screen asks for.
    fn carry_out_screen(&mut self, outcome: ScreenOutcome) -> Outcome {
        match outcome {
            ScreenOutcome::Continue => Outcome::Continue,
            ScreenOutcome::Global(key) => self.handle_global_key(key),
        }
    }

    /// Opens `overlay` over the Tracking screen, which gives it the keyboard.
    /// Returns `Outcome::Continue`, as opening never quits.
    fn open_overlay(&mut self, overlay: Overlay) -> Outcome {
        self.overlay = overlay;
        Outcome::Continue
    }

    /// Closes the dialog and carries out the chosen step of the check flow.
    fn run_dialog_action(&mut self, action: FlowAction) -> Outcome {
        self.overlay = Overlay::None;
        let outcome = self.flow.run_dialog_action(action, &mut self.doc);
        self.carry_out(outcome)
    }

    /// Handles keys that apply regardless of the screen.
    fn handle_global_key(&mut self, key: GlobalKey) -> Outcome {
        match key {
            GlobalKey::Quit => self.check_all_days_then(CheckFlow::request_quit),
            GlobalKey::Save => self.check_all_days_then(CheckFlow::request_save),
            GlobalKey::Undo => self.step_through_history(Document::undo, "Nothing to undo"),
            GlobalKey::Redo => self.step_through_history(Document::redo, "Nothing to redo"),
            GlobalKey::Help => self.open_overlay(Overlay::Help(HelpWindow::default())),
            GlobalKey::Sync => self.open_sync_dialog(),
        }
    }

    /// Opens the Sync dialog, or says which credentials it needs if any is
    /// missing. Returns `Outcome::Continue`.
    fn open_sync_dialog(&mut self) -> Outcome {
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
    fn request_booked_activities(&mut self) {
        if let (Overlay::Sync(sync), Some(moco)) = (&self.overlay, &mut self.moco)
            && let Some((request, range)) = sync.comparing()
        {
            moco.fetch_booked_activities(request, range);
        }
    }

    /// Undoes or redoes a change with `step`, and selects the day of the
    /// change; shows `nothing` if there is nothing to undo or redo. Returns
    /// `Outcome::Continue`.
    fn step_through_history(
        &mut self,
        step: fn(&mut Document) -> Option<Date>,
        nothing: &str,
    ) -> Outcome {
        match step(&mut self.doc) {
            Some(date) => self.tracking.show_restored(date, self.doc.timesheet()),
            None => self.notification.show(nothing),
        }
        Outcome::Continue
    }

    /// Sorts every day and removes empty periods on Ctrl+S and Ctrl+Q (not an
    /// unsaved change), then runs `step` of the check flow and carries out
    /// what it asks for.
    fn check_all_days_then(
        &mut self,
        step: impl FnOnce(&mut CheckFlow, &mut Document, Date) -> FlowOutcome,
    ) -> Outcome {
        let moved = self.doc.tidy_all_days(self.selected_day());
        self.tracking.follow_moved_periods(&moved);
        let outcome = step(&mut self.flow, &mut self.doc, self.today);
        self.carry_out(outcome)
    }

    /// Carries out what the check flow asks for.
    fn carry_out(&mut self, outcome: FlowOutcome) -> Outcome {
        match outcome {
            FlowOutcome::Continue => Outcome::Continue,
            FlowOutcome::Quit => Outcome::Quit,
            FlowOutcome::Notify(text) => {
                self.notification.show(text);
                Outcome::Continue
            }
            FlowOutcome::Ask(dialog) => self.open_overlay(Overlay::Dialog(dialog)),
            FlowOutcome::GoTo(date, problem) => {
                let text = self.tracking.show_problem(date, problem);
                self.notification.show(text);
                Outcome::Continue
            }
        }
    }
}
