//! The system clock, the production [`Clock`].

use jiff::civil::Date;

use crate::app::ports::Clock;

/// The system clock, in the system time zone.
pub struct SystemClock;

impl Clock for SystemClock {
    fn today(&self) -> Date {
        jiff::Zoned::now().date()
    }
}
