//! The one event queue the main loop takes everything from (ADR-0004): events
//! from a terminal reader thread and from other threads, with clock ticks in
//! between. It is generic over the event type and knows nothing about what
//! the events mean.

use std::{
    io,
    sync::mpsc::{self, Receiver, Sender},
    thread,
    time::{Duration, Instant},
};

use ratatui::crossterm::event::{self, Event};

/// What the queue hands out next: an event that was sent, or a clock tick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Received<E> {
    /// An event that a thread sent.
    Event(E),
    /// A tick interval has passed since the last tick.
    Tick,
}

/// The queue's input end, for threads that send events of type `E`.
#[derive(Debug)]
pub struct EventSender<E>(Sender<io::Result<E>>);

// Derived `Clone` would needlessly require `E: Clone`.
impl<E> Clone for EventSender<E> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<E> EventSender<E> {
    /// Queues `event`. Returns `false` if the queue is gone, so the sending
    /// thread can stop.
    pub fn send(&self, event: E) -> bool {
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
pub struct EventQueue<E> {
    sender: EventSender<E>,
    receiver: Receiver<io::Result<E>>,
    last_tick: Instant,
}

impl<E> Default for EventQueue<E> {
    fn default() -> Self {
        Self::new()
    }
}

impl<E> EventQueue<E> {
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
    pub fn sender(&self) -> EventSender<E> {
        self.sender.clone()
    }

    /// Waits for the next event, or returns [`Received::Tick`] once
    /// `tick_interval` has passed since the last tick, also while other
    /// events keep coming.
    ///
    /// # Errors
    ///
    /// Returns the error that stopped the terminal reader.
    pub fn next(&mut self, tick_interval: Duration) -> io::Result<Received<E>> {
        let deadline = self.last_tick + tick_interval;
        // The queue holds a sender itself, so only the timeout can end the wait.
        self.receiver
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .map_or_else(
                |_| {
                    self.last_tick = Instant::now();
                    Ok(Received::Tick)
                },
                |event| event.map(Received::Event),
            )
    }
}

/// Starts a thread that reads the terminal and queues what `convert` makes
/// of each terminal event; `None` queues nothing. It stops after a read
/// error, which it queues, or when the queue is gone.
///
/// The thread is never joined: it may be blocked waiting for input when the
/// app quits, and ends with the process.
pub fn spawn_terminal_reader<E: Send + 'static>(
    sender: EventSender<E>,
    convert: fn(Event) -> Option<E>,
) {
    thread::spawn(move || while forward(event::read(), &sender, convert) {});
}

/// Queues what `convert` makes of a terminal read. Returns whether to keep
/// reading.
fn forward<E>(
    read: io::Result<Event>,
    sender: &EventSender<E>,
    convert: fn(Event) -> Option<E>,
) -> bool {
    match read {
        Ok(event) => convert(event).is_none_or(|event| sender.send(event)),
        Err(error) => {
            sender.fail(error);
            false
        }
    }
}
