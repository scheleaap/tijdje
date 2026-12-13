//! The time-ordered copy of a day that checks work on.

use jiff::civil::Date;

use super::super::ConsistencyProblem;
use super::Day;

/// A day sorted and without empty periods, for checks that don't depend on
/// the order on screen.
pub(super) struct SortedDay {
    pub(super) day: Day,
    /// For each period of `day`, the index of the same period on screen.
    on_screen: Vec<usize>,
}

impl SortedDay {
    /// Returns a sorted copy of `day` without empty periods, remembering where each
    /// of its periods is on screen.
    pub(super) fn of(day: &Day) -> Self {
        let mut day = day.clone();
        let moved = day.periods.normalize();
        let mut on_screen = vec![0; day.periods.len()];
        for (old, new) in moved.into_iter().enumerate() {
            if let Some(new) = new {
                on_screen[new] = old;
            }
        }
        SortedDay { day, on_screen }
    }

    /// Returns the day's consistency problem, with the periods involved as indices
    /// on screen.
    pub(super) fn consistency_problem(
        &self,
        date: Date,
        today: Date,
    ) -> Option<ConsistencyProblem> {
        let mut problem = self.day.check(date, today)?;
        for index in &mut problem.periods {
            *index = self.on_screen[*index];
        }
        Some(problem)
    }

    /// Returns the indices on screen of the periods with a period warning: an
    /// unusual time, or needlessly splitting the period before it in time.
    pub(super) fn period_warnings(&self) -> Vec<usize> {
        let periods = &self.day.periods;
        (0..periods.len())
            .filter(|&index| {
                let period = &periods[index];
                let previous = index.checked_sub(1).map(|i| &periods[i]);
                period.has_unusual_time() || previous.is_some_and(|p| period.needlessly_splits(p))
            })
            .map(|index| self.on_screen[index])
            .collect()
    }
}
