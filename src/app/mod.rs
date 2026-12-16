//! Interactive application state and key handling. Drawing lives in `render`.

mod active_input;
mod check_flow;
mod dialog;
mod document;
mod edits;
mod event;
mod field_clipboard;
mod focus;
mod help;
mod keys;
mod period_types;
pub mod ports;
mod radio_group;
mod render;
mod screen;
mod session;
mod sync_controller;
mod sync_dialog;
mod tracking;

use std::path::{Path, PathBuf};

use jiff::civil::Date;
use ratatui::crossterm::event::KeyEvent;

use check_flow::{CheckFlow, FlowOutcome, Storage};
use dialog::{Dialog, FlowAction};
use document::Document;
pub use event::{AppEvent, TickRate};
use field_clipboard::FieldClipboard;
pub use focus::{Field, FieldFocus, Focus};
use help::HelpWindow;
use keys::GlobalKey;
pub use period_types::NonWorkingType;
use ports::{Clipboard, Clock, Moco};
use screen::{Notification, ScreenContext, ScreenOutcome};
use session::Session;
use sync_controller::{SyncController, SyncEffect};
use tracking::TrackingScreen;

use crate::{
    domain::Timesheet,
    store::{self, FileSystem, LoadError},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Continue,
    Quit,
}

/// What `App` has open over the Tracking screen besides the Sync dialog: an
/// app-wide dialog or help. It has the keyboard; without one, and without
/// the Sync dialog, the Tracking screen has it.
enum Overlay {
    None,
    Dialog(Dialog<FlowAction>),
    Help(HelpWindow),
}

pub struct App {
    /// The open document, with undo/redo and what changed since it was
    /// opened.
    session: Session,
    /// Checking all days before saving or quitting, saving and quitting.
    flow: CheckFlow,
    clipboard: FieldClipboard,
    /// The Sync dialog, while open, and the requests to Moco it makes.
    sync: SyncController,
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
            session: Session::new(Document::new(timesheet)),
            flow: CheckFlow::new(storage),
            clipboard: FieldClipboard::new(),
            sync: SyncController::default(),
            clock,
            today,
            notification: Notification::default(),
            overlay: Overlay::None,
            tracking: TrackingScreen::new(today),
        };
        app.tracking.fit_focus_to_period(app.session.timesheet());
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
        self.session.timesheet()
    }

    /// Whether the Help window is open over the Tracking screen.
    pub fn shows_help(&self) -> bool {
        matches!(self.overlay, Overlay::Help(_))
    }

    /// Uses `clipboard` for Ctrl+C/Ctrl+V; without one, they do nothing.
    pub fn set_clipboard(&mut self, clipboard: Box<dyn Clipboard>) {
        self.clipboard.set(clipboard);
    }

    /// Sends requests to Moco to `moco`; without it, F5 only says that the
    /// credentials to reach Moco are missing.
    pub fn set_moco(&mut self, moco: Box<dyn Moco>) {
        self.sync.set_moco(moco);
    }

    /// Names `path` as the config file the Moco credentials come from, for
    /// F5 to say where they are missing.
    pub fn set_moco_config_path(&mut self, path: &Path) {
        self.sync.set_config_path(path);
    }

    /// Returns how often the event queue must tick: fast while a spinner
    /// animates.
    pub fn tick_rate(&self) -> TickRate {
        self.sync.tick_rate()
    }

    /// Reads today from the clock again, so balances, warnings and checks
    /// follow a date change; the selected day stays.
    pub fn refresh_today(&mut self) {
        self.today = self.clock.today();
    }

    pub fn has_unsaved_changes(&self) -> bool {
        self.session.has_unsaved_changes()
    }

    /// Handles a key press. Afterwards, focus is on a field the focused
    /// period has: whatever the key changed, a part-of-day period has the
    /// part-of-day field instead of From and To.
    pub fn handle_key(&mut self, key: KeyEvent) -> Outcome {
        let outcome = self.dispatch_key(key);
        self.tracking.fit_focus_to_period(self.session.timesheet());
        outcome
    }

    /// Handles an event from the event queue: a key as [`App::handle_key`]
    /// does; any other event reads today from the clock again, as a new
    /// frame follows it. A tick animates the Sync dialog's spinner, and
    /// booked activities and written days go to the Sync dialog.
    pub fn handle_event(&mut self, event: AppEvent) -> Outcome {
        match event {
            AppEvent::Key(key) => self.handle_key(key),
            event => {
                self.refresh_today();
                self.sync
                    .handle_event(event, self.session.timesheet(), self.today);
                Outcome::Continue
            }
        }
    }

    /// Runs the steps every key needs, then hands the key to whoever has the
    /// keyboard: the Sync dialog, the overlay or else the Tracking screen.
    fn dispatch_key(&mut self, key: KeyEvent) -> Outcome {
        // The date may have changed while waiting for this key.
        self.refresh_today();
        self.notification.clear();
        self.tracking.clear_highlight();
        if self.sync.is_open() {
            let effect = self.sync.handle_key(key);
            self.carry_out_sync(effect);
            return Outcome::Continue;
        }
        match &mut self.overlay {
            Overlay::Dialog(dialog) => match dialog.handle_key(key, FlowAction::Cancel) {
                Some(action) => self.run_dialog_action(action),
                None => Outcome::Continue,
            },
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
            session: &mut self.session,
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
        let outcome = self.flow.run_dialog_action(action, &mut self.session);
        self.carry_out(outcome)
    }

    /// Handles keys that apply regardless of the screen.
    fn handle_global_key(&mut self, key: GlobalKey) -> Outcome {
        match key {
            GlobalKey::Quit => self.check_all_days_then(CheckFlow::request_quit),
            GlobalKey::Save => self.check_all_days_then(CheckFlow::request_save),
            GlobalKey::Undo => self.step_through_history(Session::undo, "Nothing to undo"),
            GlobalKey::Redo => self.step_through_history(Session::redo, "Nothing to redo"),
            GlobalKey::Help => self.open_overlay(Overlay::Help(HelpWindow::default())),
            GlobalKey::Sync => {
                let effect = self.sync.open(self.selected_day());
                self.carry_out_sync(effect);
                Outcome::Continue
            }
        }
    }

    /// Carries out what the Sync controller asks for.
    fn carry_out_sync(&mut self, effect: SyncEffect) {
        match effect {
            SyncEffect::None => {}
            SyncEffect::Notify(text) => self.notification.show(text),
            SyncEffect::GoTo(date) => {
                let (tracking, mut cx) = self.tracking_with_context();
                tracking.go_to_day(date, &mut cx);
            }
        }
    }

    /// Undoes or redoes a change with `step`, and selects the day of the
    /// change; shows `nothing` if there is nothing to undo or redo. Returns
    /// `Outcome::Continue`.
    fn step_through_history(
        &mut self,
        step: fn(&mut Session) -> Option<Date>,
        nothing: &str,
    ) -> Outcome {
        match step(&mut self.session) {
            Some(date) => self.tracking.show_restored(date, self.session.timesheet()),
            None => self.notification.show(nothing),
        }
        Outcome::Continue
    }

    /// Sorts every day and removes empty periods on Ctrl+S and Ctrl+Q (not an
    /// unsaved change), then runs `step` of the check flow and carries out
    /// what it asks for.
    fn check_all_days_then(
        &mut self,
        step: impl FnOnce(&mut CheckFlow, &mut Session, Date) -> FlowOutcome,
    ) -> Outcome {
        let moved = self.session.tidy_all_days(self.selected_day());
        self.tracking.follow_moved_periods(&moved);
        let outcome = step(&mut self.flow, &mut self.session, self.today);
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
