//! The consistency rules: what makes a day fail the consistency check.

use jiff::civil::Date;

use super::{Absence, Day, Extent, ExtentKind, PartOfDay, Period, PeriodType, Timesheet};

/// Why a day fails the consistency check, and which periods are involved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsistencyProblem {
    pub message: String,
    /// Indices of the periods involved.
    pub periods: Vec<usize>,
}

/// A day that fails the consistency check, with its problem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InconsistentDay {
    pub date: Date,
    pub problem: ConsistencyProblem,
}

impl Day {
    /// Returns the first consistency problem of the day on `date`, if any.
    pub fn check(&self, date: Date, today: Date) -> Option<ConsistencyProblem> {
        self.check_from_is_set()
            .or_else(|| self.check_from_before_to())
            .or_else(|| self.check_no_overlaps())
            .or_else(|| self.check_open_period(date, today))
            .or_else(|| self.check_one_period_per_absence())
            .or_else(|| self.check_project_on_work_periods())
            .or_else(|| self.check_no_project_on_non_working_periods())
            .or_else(|| self.check_no_part_of_day_on_breaks())
            .or_else(|| {
                PartOfDay::ALL
                    .into_iter()
                    .find_map(|part| self.check_at_most_one(part))
            })
            .or_else(|| self.check_no_full_day_with_a_half())
    }

    fn check_from_is_set(&self) -> Option<ConsistencyProblem> {
        self.first_period_where(
            |p| matches!(p.extent, Extent::FromTo { from: None, .. }),
            |p| format!("Period {} has no From or part of day", p.label()),
        )
    }

    fn check_from_before_to(&self) -> Option<ConsistencyProblem> {
        self.first_period_where(
            |p| matches!((p.from(), p.to()), (Some(from), Some(to)) if from >= to),
            |p| format!("Period {}: From is not before To", p.label()),
        )
    }

    /// Returns the problem of overlapping periods, if any; only from–to periods can overlap.
    fn check_no_overlaps(&self) -> Option<ConsistencyProblem> {
        let from_to_periods: Vec<usize> = self
            .periods
            .sorted_indices()
            .into_iter()
            .filter(|&i| self.periods[i].extent.kind() == ExtentKind::FromTo)
            .collect();
        from_to_periods.windows(2).find_map(|pair| {
            let (earlier, later) = (&self.periods[pair[0]], &self.periods[pair[1]]);
            let message = match (earlier.to(), later.from()) {
                (Some(to), Some(from)) if from < to => {
                    format!("{} overlaps {}", earlier.label(), later.label())
                }
                (None, Some(_)) => format!(
                    "Open period {} is followed by {}",
                    earlier.label(),
                    later.label()
                ),
                _ => return None,
            };
            Some(ConsistencyProblem {
                message,
                periods: pair.to_vec(),
            })
        })
    }

    fn check_open_period(&self, date: Date, today: Date) -> Option<ConsistencyProblem> {
        if date == today {
            return None;
        }
        let when = if date < today { "past" } else { "future" };
        self.first_period_where(Period::is_open, |p| {
            format!("Open period {} on a {when} day", p.label())
        })
    }

    fn check_one_period_per_absence(&self) -> Option<ConsistencyProblem> {
        Absence::ALL.into_iter().find_map(|absence| {
            let periods: Vec<usize> = (0..self.periods.len())
                .filter(|&i| self.periods[i].period_type.absence() == Some(absence))
                .collect();
            (periods.len() > 1).then(|| ConsistencyProblem {
                message: format!("More than one {} period", absence.name()),
                periods,
            })
        })
    }

    /// Returns the problem of a work period without a project, if any. Also an
    /// open period on the current day needs a project.
    fn check_project_on_work_periods(&self) -> Option<ConsistencyProblem> {
        self.first_period_where(
            |p| p.period_type.is_working() && p.project.is_none(),
            |p| format!("Work period {} has no project", p.label()),
        )
    }

    fn check_no_project_on_non_working_periods(&self) -> Option<ConsistencyProblem> {
        self.first_period_where(
            |p| !p.period_type.is_working() && p.project.is_some(),
            |p| format!("Non-working period {} has a project", p.label()),
        )
    }

    fn check_no_part_of_day_on_breaks(&self) -> Option<ConsistencyProblem> {
        self.first_period_where(
            |p| p.period_type == PeriodType::Break && p.part_of_day().is_some(),
            |p| format!("A break can't be a part of day ({})", p.label()),
        )
    }

    /// Returns a problem when more than one period has `part` as its part of day,
    /// e.g. "More than one 1st half".
    fn check_at_most_one(&self, part: PartOfDay) -> Option<ConsistencyProblem> {
        let periods = self.indices_where(|p| p.part_of_day() == Some(part));
        (periods.len() > 1).then(|| ConsistencyProblem {
            message: format!("More than one {}", part.label().to_lowercase()),
            periods,
        })
    }

    fn check_no_full_day_with_a_half(&self) -> Option<ConsistencyProblem> {
        let has_full_day = self
            .periods
            .iter()
            .any(|p| p.part_of_day() == Some(PartOfDay::FullDay));
        // The full day and the halves.
        let periods = self.indices_where(|p| p.part_of_day().is_some());
        (has_full_day && periods.len() > 1).then(|| ConsistencyProblem {
            message: "Full day together with a half".to_owned(),
            periods,
        })
    }

    /// Returns the indices of the periods matching `matches`.
    fn indices_where(&self, matches: impl Fn(&Period) -> bool) -> Vec<usize> {
        (0..self.periods.len())
            .filter(|&i| matches(&self.periods[i]))
            .collect()
    }

    /// Returns a problem for the first period matching `fails`, described by `message`.
    fn first_period_where(
        &self,
        fails: impl Fn(&Period) -> bool,
        message: impl Fn(&Period) -> String,
    ) -> Option<ConsistencyProblem> {
        let index = self.periods.iter().position(fails)?;
        Some(ConsistencyProblem {
            message: message(&self.periods[index]),
            periods: vec![index],
        })
    }
}

impl Timesheet {
    /// Returns the earliest day that fails the consistency check, with its problem.
    pub fn first_inconsistent_day(&self, today: Date) -> Option<InconsistentDay> {
        self.days.iter().find_map(|(&date, day)| {
            day.check(date, today)
                .map(|problem| InconsistentDay { date, problem })
        })
    }
}
