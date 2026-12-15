//! A spinner that shows that background work runs, one frame per clock
//! tick.

/// The frames of a spinner, one per tick.
const FRAMES: [char; 10] = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];

/// A spinner, advanced by clock ticks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(in crate::app) struct Spinner {
    /// The clock ticks since the spinner started.
    ticks: usize,
}

impl Spinner {
    /// Advances the spinner one frame.
    pub fn tick(&mut self) {
        self.ticks += 1;
    }

    /// Returns the frame to show.
    pub fn frame(self) -> char {
        FRAMES[self.ticks % FRAMES.len()]
    }
}
