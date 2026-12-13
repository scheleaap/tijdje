//! `Day`, `Periods`, `Period` and `Timesheet`.

use std::collections::BTreeMap;

use jiff::civil::Date;

use super::{Absence, Minutes, calendar};

mod day;
mod indicators;
mod period;
mod periods;
mod sorted;
mod work_until;

pub use indicators::{DayIndicator, PeriodIndicator};
pub use period::{Extent, ExtentKind, PartOfDay, Period};
pub use periods::Periods;
pub use work_until::WORK_UNTIL_TARGET;

/// A day of the timesheet: its expected working time, day note and periods.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Day {
    pub regular_expected_working_time: Option<Minutes>,
    /// The day note: a remark attached to the day as a whole.
    pub day_note: Option<String>,
    pub periods: Periods,
}

/// Stands in for days that aren't in the timesheet.
static EMPTY_DAY: Day = Day {
    regular_expected_working_time: None,
    day_note: None,
    periods: Periods::new(),
};

/// All recorded days, by date.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Timesheet {
    pub days: BTreeMap<Date, Day>,
}

impl Timesheet {
    /// Returns the day on `date`; empty if it isn't in the timesheet.
    pub fn day(&self, date: Date) -> &Day {
        self.days.get(&date).unwrap_or(&EMPTY_DAY)
    }

    /// Returns the day on `date` for changing it; added to the timesheet if it isn't there.
    pub fn day_mut(&mut self, date: Date) -> &mut Day {
        self.days.entry(date).or_default()
    }

    /// Replaces the day on `date`.
    pub fn set_day(&mut self, date: Date, day: Day) {
        self.days.insert(date, day);
    }

    /// Tidies every day: removes empty periods and sorts the rest (see
    /// [`Periods::normalize`]). Returns, for each old period index on `date`,
    /// its new index (`None` if it was removed); empty if `date` has no day.
    pub fn tidy_all_days(&mut self, date: Date) -> Vec<Option<usize>> {
        let mut moved_on_date = Vec::new();
        for (&day_date, day) in &mut self.days {
            let moved = day.periods.normalize();
            if day_date == date {
                moved_on_date = moved;
            }
        }
        moved_on_date
    }

    /// Returns the worked time on `date`, or `None` when nothing is recorded that day.
    pub fn worked_time_on(&self, date: Date) -> Option<Minutes> {
        let day = self.day(date);
        (!day.is_empty()).then(|| day.worked_time())
    }

    /// Returns the absence shown on `date`, if any (see `Day::absence`).
    pub fn absence_on(&self, date: Date) -> Option<Absence> {
        self.day(date).absence()
    }

    /// Returns the day balance on `date`, from the first recorded day up to and including `today`.
    pub fn day_balance_on(&self, date: Date, today: Date) -> Option<Minutes> {
        self.has_balances_on(date, today)
            .then(|| self.day(date).day_balance())
    }

    /// Returns the sum of day balances from the first recorded day up to and including `date`.
    pub fn total_balance_on(&self, date: Date, today: Date) -> Option<Minutes> {
        if !self.has_balances_on(date, today) {
            return None;
        }
        let first = self.first_recorded_day()?;
        Some(
            std::iter::successors(Some(first), |&d| Some(calendar::next_weekday(d)))
                .take_while(|&d| d <= date)
                .map(|d| self.day(d).day_balance())
                .sum(),
        )
    }

    /// Returns the earliest day with at least one period that isn't empty.
    pub fn first_recorded_day(&self) -> Option<Date> {
        self.days
            .iter()
            .find(|(_, day)| !day.is_empty())
            .map(|(&date, _)| date)
    }

    /// Returns whether `date` is on or after the first recorded day.
    fn is_tracked(&self, date: Date) -> bool {
        self.first_recorded_day().is_some_and(|first| date >= first)
    }

    /// Balances are shown from the first recorded day up to and including today.
    fn has_balances_on(&self, date: Date, today: Date) -> bool {
        self.is_tracked(date) && date <= today
    }
}
