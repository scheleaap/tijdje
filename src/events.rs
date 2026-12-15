//! The one event queue the main loop takes everything from (ADR-0004): key
//! events from a reader thread, clock ticks and, from other threads, results
//! of background work.

use std::{
    io,
    sync::mpsc::{self, Receiver, Sender},
    thread,
    time::{Duration, Instant},
};

use ratatui::crossterm::event::{self, Event, KeyEvent, KeyEventKind};

use crate::{
    domain::BookedActivity,
    moco::{MocoError, RequestId},
};

/// An event for the App, taken from the event queue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppEvent {
    /// A key press.
    Key(KeyEvent),
    /// A change of the terminal size; the next frame fills the new size.
    Resize,
    /// A clock tick, so the App notices a new day and animates spinners.
    Tick,
    /// The result of [`crate::moco::Moco::fetch_booked_activities`] for
    /// `request`: the booked activities, or why fetching them failed.
    BookedActivities {
        request: RequestId,
        activities: Result<Vec<BookedActivity>, MocoError>,
    },
    /// The outcome of [`crate::moco::Moco::write_day`] for `request`: done,
    /// or the error that stopped it.
    DayWritten {
        request: RequestId,
        result: Result<(), MocoError>,
    },
}

/// How often the queue ticks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TickRate {
    /// Often enough to notice a new day.
    Slow,
    /// Often enough to animate a spinner, while background work runs.
    Fast,
}

impl TickRate {
    fn interval(self) -> Duration {
        match self {
            Self::Slow => Duration::from_secs(60),
            Self::Fast => Duration::from_millis(100),
        }
    }
}

/// The queue's input end, for threads that send events.
#[derive(Debug, Clone)]
pub struct EventSender(Sender<io::Result<AppEvent>>);

impl EventSender {
    /// Queues `event`. Returns `false` if the queue is gone, so the sending
    /// thread can stop.
    pub fn send(&self, event: AppEvent) -> bool {
        self.0.send(Ok(event)).is_ok()
    }

    /// Queues an error that ends the main loop.
    fn fail(&self, error: io::Error) {
        // Without a queue, nobody is left to tell.
        let _ = self.0.send(Err(error));
    }
}

/// The queue the main loop takes its events from, with ticks in between.
#[derive(Debug)]
pub struct EventQueue {
    sender: EventSender,
    receiver: Receiver<io::Result<AppEvent>>,
    last_tick: Instant,
}

impl Default for EventQueue {
    fn default() -> Self {
        Self::new()
    }
}

impl EventQueue {
    /// Creates an empty queue; its first tick is due one interval from now.
    pub fn new() -> Self {
        let (sender, receiver) = mpsc::channel();
        Self {
            sender: EventSender(sender),
            receiver,
            last_tick: Instant::now(),
        }
    }

    /// Returns a sender for other threads to queue events with.
    pub fn sender(&self) -> EventSender {
        self.sender.clone()
    }

    /// Waits for the next event, or returns [`AppEvent::Tick`] once an
    /// interval of `rate` has passed since the last tick, also while other
    /// events keep coming.
    ///
    /// # Errors
    ///
    /// Returns the error that stopped the terminal reader.
    pub fn next(&mut self, rate: TickRate) -> io::Result<AppEvent> {
        let deadline = self.last_tick + rate.interval();
        // The queue holds a sender itself, so only the timeout can end the wait.
        self.receiver
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .unwrap_or_else(|_| {
                self.last_tick = Instant::now();
                Ok(AppEvent::Tick)
            })
    }
}

/// Starts a thread that reads the terminal and queues key presses and size
/// changes. It stops after a read error, which it queues, or when the queue is
/// gone.
///
/// The thread is never joined: it may be blocked waiting for input when the
/// app quits, and ends with the process.
pub fn spawn_terminal_reader(sender: EventSender) {
    thread::spawn(move || while forward(event::read(), &sender) {});
}

/// Queues what the App needs from a terminal read. Returns whether to keep
/// reading.
fn forward(read: io::Result<Event>, sender: &EventSender) -> bool {
    match read {
        Ok(event) => app_event(event).is_none_or(|event| sender.send(event)),
        Err(error) => {
            sender.fail(error);
            false
        }
    }
}

/// Returns the App's event for a terminal event, if it needs one.
fn app_event(event: Event) -> Option<AppEvent> {
    match event {
        Event::Key(key) if key.kind == KeyEventKind::Press => Some(AppEvent::Key(key)),
        Event::Resize(..) => Some(AppEvent::Resize),
        _ => None,
    }
}
