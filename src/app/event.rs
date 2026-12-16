//! The events the App handles, and how often it needs clock ticks.

use std::time::Duration;

use ratatui::crossterm::event::{Event, KeyEvent, KeyEventKind};

use super::ports::{MocoError, RequestId};
use crate::domain::BookedActivity;

/// An event for the App: from the terminal, the clock or background work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppEvent {
    /// A key press.
    Key(KeyEvent),
    /// A change of the terminal size; the next frame fills the new size.
    Resize,
    /// A clock tick, so the App notices a new day and animates spinners.
    Tick,
    /// The result of [`super::ports::Moco::fetch_booked_activities`].
    BookedActivities {
        /// The request this answers.
        request: RequestId,
        /// The booked activities, or why fetching them failed.
        activities: Result<Vec<BookedActivity>, MocoError>,
    },
    /// The outcome of [`super::ports::Moco::write_day`].
    DayWritten {
        /// The request this answers.
        request: RequestId,
        /// Done, or the error that stopped the day's writes.
        result: Result<(), MocoError>,
    },
}

impl AppEvent {
    /// Returns the App's event for a terminal event, if it needs one: key
    /// presses and size changes.
    pub fn from_terminal(event: Event) -> Option<Self> {
        match event {
            Event::Key(key) if key.kind == KeyEventKind::Press => Some(Self::Key(key)),
            Event::Resize(..) => Some(Self::Resize),
            _ => None,
        }
    }
}

/// How often the App needs a clock tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TickRate {
    /// Often enough to notice a new day.
    Slow,
    /// Often enough to animate a spinner, while background work runs.
    Fast,
}

impl TickRate {
    /// Returns the time between two ticks.
    pub fn interval(self) -> Duration {
        match self {
            Self::Slow => Duration::from_secs(60),
            Self::Fast => Duration::from_millis(100),
        }
    }
}
