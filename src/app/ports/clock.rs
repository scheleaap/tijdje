//! The port to the clock that says which day is today, so tests can use a
//! fake one.

use jiff::civil::Date;

/// Says which day is today.
pub trait Clock {
    /// Returns today's date.
    fn today(&self) -> Date;
}
