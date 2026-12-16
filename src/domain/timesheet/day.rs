//! A day's note, its shown empty period, times and absences.

use std::borrow::Cow;

use super::super::{Absence, Minutes, PeriodType};
use super::{Day, Period, Periods};

/// 7h12m.
pub const DEFAULT_REGULAR_EXPECTED_WORKING_TIME: Minutes = Minutes(432);

impl Day {
    /// Returns whether the day has no periods at all; the right panel then shows one
    /// empty period, which only becomes a real period once something is
    /// filled in.
    pub fn shows_empty_period(&self) -> bool {
        self.periods.is_empty()
    }

    /// Returns the day as the right panel shows it: with one empty period if it has
    /// no periods.
    pub fn as_shown(&self) -> Cow<'_, Day> {
        if self.shows_empty_period() {
            let mut day = self.clone();
            day.periods.add();
            Cow::Owned(day)
        } else {
            Cow::Borrowed(self)
        }
    }

    /// Runs `edit` on the periods as the right panel shows them. On a day
    /// without periods, `edit` sees the empty period the day shows; it only
    /// becomes a real period if `edit` fills something in. Periods emptied
    /// on a day with periods stay (they are tidied away later).
    pub fn edit_as_shown<R>(&mut self, edit: impl FnOnce(&mut Periods) -> R) -> R {
        let showed_empty_period = self.shows_empty_period();
        if showed_empty_period {
            self.periods.add();
        }
        let result = edit(&mut self.periods);
        if showed_empty_period && self.periods.has_only_empty_periods() {
            self.periods = Periods::new();
        }
        result
    }

    /// Returns whether the day is empty, i.e. has no periods other than empty periods. Its day note
    /// doesn't count: a day with only a day note is empty too.
    pub fn is_empty(&self) -> bool {
        self.periods.has_only_empty_periods()
    }

    /// Sets the day note to `text`; empty text or only spaces is no day note.
    pub fn set_day_note(&mut self, text: &str) {
        self.day_note = (!text.trim().is_empty()).then(|| text.to_owned());
    }

    /// Returns whether the day has a day note or a period that isn't empty; only
    /// such days are saved.
    pub fn has_content(&self) -> bool {
        self.day_note.is_some() || !self.is_empty()
    }

    /// Returns the total duration of the day's work periods.
    pub fn worked_time(&self) -> Minutes {
        self.periods
            .iter()
            .filter(|p| p.period_type == PeriodType::Work)
            .filter_map(|p| self.duration_of(p))
            .sum()
    }

    /// Returns the total duration of the day's work periods on `project`;
    /// project names match after trimming, ignoring case.
    pub fn worked_time_on_project(&self, project: &str) -> Minutes {
        self.periods
            .iter()
            .filter(|p| p.period_type == PeriodType::Work)
            .filter(|p| {
                p.project
                    .as_deref()
                    .is_some_and(|name| name.trim().eq_ignore_ascii_case(project.trim()))
            })
            .filter_map(|p| self.duration_of(p))
            .sum()
    }

    /// Returns the day's first open period, still running without a To.
    pub fn open_period(&self) -> Option<&Period> {
        self.periods.iter().find(|period| period.is_open())
    }

    /// Returns the duration of `period` on this day: a part of day depends on the
    /// day's regular expected working time.
    pub fn duration_of(&self, period: &Period) -> Option<Minutes> {
        period.duration(self.regular_expected_working_time())
    }

    /// Returns the stored regular expected working time, or the default.
    pub fn regular_expected_working_time(&self) -> Minutes {
        self.regular_expected_working_time
            .unwrap_or(DEFAULT_REGULAR_EXPECTED_WORKING_TIME)
    }

    /// Returns the total duration of the day's absences.
    pub fn absence_time(&self) -> Minutes {
        self.periods
            .iter()
            .filter(|p| p.period_type.absence().is_some())
            .filter_map(|p| self.duration_of(p))
            .sum()
    }

    /// Returns the regular expected working time minus the absences.
    pub fn actual_expected_working_time(&self) -> Minutes {
        self.regular_expected_working_time() - self.absence_time()
    }

    /// Returns the absence shown for the day: sick, then vacation, then holiday.
    pub fn absence(&self) -> Option<Absence> {
        self.periods
            .iter()
            .filter_map(|p| p.period_type.absence())
            .min()
    }

    /// Returns the worked time minus the actual expected working time.
    pub fn day_balance(&self) -> Minutes {
        self.worked_time() - self.actual_expected_working_time()
    }
}
