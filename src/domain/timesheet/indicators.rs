//! The period and day indicators.

use jiff::civil::Date;

use super::super::{Absence, PeriodType};
use super::sorted::SortedDay;
use super::{Day, Timesheet};

/// What the indicator left of From shows for a period.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeriodIndicator {
    /// The period is involved in the day's current consistency problem.
    ConsistencyFailure,
    /// The period is allowed but likely a mistake.
    PeriodWarning,
    /// The period is a non-working period of this type.
    NonWorking(PeriodType),
}

/// What the day indicator in the left panel shows for a day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DayIndicator {
    /// The day has a day warning; it wins over an absence.
    DayWarning,
    /// The day's absence indicator.
    Absence(Absence),
    /// The day has a free period; the lowest priority.
    Free,
}

impl Day {
    /// Returns the indicator left of From for each period on screen: a consistency
    /// failure, else a period warning, else a non-working period's type.
    /// Determined live, on the periods in time order without empty periods.
    pub fn period_indicators(&self, date: Date, today: Date) -> Vec<Option<PeriodIndicator>> {
        let mut indicators: Vec<Option<PeriodIndicator>> = self
            .periods
            .iter()
            .map(|p| {
                (!p.period_type.is_working()).then_some(PeriodIndicator::NonWorking(p.period_type))
            })
            .collect();
        let sorted = SortedDay::of(self);
        for index in sorted.period_warnings() {
            indicators[index] = Some(PeriodIndicator::PeriodWarning);
        }
        if let Some(problem) = sorted.consistency_problem(date, today) {
            for index in problem.periods {
                indicators[index] = Some(PeriodIndicator::ConsistencyFailure);
            }
        }
        indicators
    }
}

impl Timesheet {
    /// Returns whether a day fails the consistency check, or is an empty day before
    /// today from the first recorded day on.
    pub fn has_day_warning_on(&self, date: Date, today: Date) -> bool {
        let day = self.day(date);
        if day.is_empty() {
            self.is_tracked(date) && date < today
        } else {
            SortedDay::of(day)
                .consistency_problem(date, today)
                .is_some()
        }
    }

    /// Returns the day indicator on `date`: the day warning, else the absence
    /// indicator, else free if the day has a free period.
    pub fn day_indicator_on(&self, date: Date, today: Date) -> Option<DayIndicator> {
        self.has_day_warning_on(date, today)
            .then_some(DayIndicator::DayWarning)
            .or_else(|| self.absence_on(date).map(DayIndicator::Absence))
            .or_else(|| self.has_free_period_on(date).then_some(DayIndicator::Free))
    }

    /// Returns whether `date` has a free period.
    fn has_free_period_on(&self, date: Date) -> bool {
        self.day(date)
            .periods
            .iter()
            .any(|p| p.period_type == PeriodType::Free)
    }
}
