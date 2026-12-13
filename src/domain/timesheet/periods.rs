//! A day's periods in screen order, and all their editing.

use std::ops::Deref;

use super::super::{PeriodType, TimeOfDay};
use super::{Extent, ExtentKind, PartOfDay, Period};

/// A day's periods in the order on screen. Anyone can read them; they only
/// change through the operations below, which keep the rules in one place.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Periods(Vec<Period>);

impl Deref for Periods {
    type Target = [Period];

    fn deref(&self) -> &[Period] {
        &self.0
    }
}

impl From<Vec<Period>> for Periods {
    fn from(periods: Vec<Period>) -> Self {
        Self(periods)
    }
}

impl FromIterator<Period> for Periods {
    fn from_iter<I: IntoIterator<Item = Period>>(iter: I) -> Self {
        Self(iter.into_iter().collect())
    }
}

impl<'a> IntoIterator for &'a Periods {
    type Item = &'a Period;
    type IntoIter = std::slice::Iter<'a, Period>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl Periods {
    /// Creates an empty list of periods.
    pub const fn new() -> Self {
        Self(Vec::new())
    }

    /// Returns whether every period is empty (also when there are none).
    pub fn has_only_empty_periods(&self) -> bool {
        self.0.iter().all(Period::is_empty)
    }

    /// Adds an empty work period at the end whose From is the last period's
    /// To (empty after a part-of-day period). Returns its index.
    pub fn add(&mut self) -> usize {
        let from = self.0.last().and_then(Period::to);
        self.0.push(Period {
            extent: Extent::FromTo { from, to: None },
            ..Period::default()
        });
        self.0.len() - 1
    }

    /// Sets the From of the period at `index`, if there is one, making it a
    /// from–to period. Changes nothing else.
    pub fn set_from(&mut self, index: usize, from: Option<TimeOfDay>) {
        if let Some(period) = self.0.get_mut(index) {
            period.extent = Extent::FromTo {
                from,
                to: period.to(),
            };
        }
    }

    /// Sets the To of the period at `index`, if there is one, making it a
    /// from–to period. If the next from–to period's From was equal to the old
    /// To, it moves along, so consecutive periods stay connected; part-of-day
    /// and empty periods in between are skipped. Clearing a To, or filling in
    /// the To of an open period, leaves the next From alone.
    pub fn set_to(&mut self, index: usize, to: Option<TimeOfDay>) {
        let old_to = self.0.get_mut(index).and_then(|period| {
            let old_to = period.to();
            period.extent = Extent::FromTo {
                from: period.from(),
                to,
            };
            old_to
        });
        let next = self
            .next_from_to_period(index)
            .and_then(|next| self.0.get_mut(next));
        if let (Some(old_to), Some(_), Some(next)) = (old_to, to, next)
            && next.from() == Some(old_to)
        {
            next.extent = Extent::FromTo {
                from: to,
                to: next.to(),
            };
        }
    }

    /// Sets the project of the period at `index`, if there is one; empty
    /// text or only spaces is no project.
    pub fn set_project(&mut self, index: usize, text: &str) {
        if let Some(period) = self.0.get_mut(index) {
            period.set_project(text);
        }
    }

    /// Sets the notes of the period at `index`, if there is one; empty text
    /// is no notes.
    pub fn set_notes(&mut self, index: usize, text: &str) {
        if let Some(period) = self.0.get_mut(index) {
            period.notes = (!text.is_empty()).then(|| text.to_owned());
        }
    }

    /// Switches the period at `index`, if there is one, to `extent`. A part
    /// of day replaces the times; switching to from–to only applies to a
    /// part-of-day period, and a from–to period keeps its times.
    pub fn switch_extent(&mut self, index: usize, extent: Extent) {
        if let Some(period) = self.0.get_mut(index)
            && (extent.kind() == ExtentKind::PartOfDay
                || period.extent.kind() == ExtentKind::PartOfDay)
        {
            period.extent = extent;
        }
    }

    /// Checks `period_type` on the period at `index`, or unchecks it (back to
    /// work) if it was already checked. Checking an absence on the day's only
    /// period, while it has no times, part of day or project, makes it a full day.
    /// Unchecking an absence removes the full day while it is still the only
    /// period and still a full day, even one set by hand. Times are never
    /// filled in or cleared.
    pub fn toggle_period_type(&mut self, index: usize, period_type: PeriodType) {
        let is_only_period = self.0.len() == 1;
        if let Some(period) = self.0.get_mut(index) {
            let unchecking = period.period_type == period_type;
            let full_day = Extent::PartOfDay(PartOfDay::FullDay);
            period.period_type = if unchecking {
                PeriodType::Work
            } else {
                period_type
            };
            let full_day_applies = is_only_period && period_type.absence().is_some();
            if full_day_applies && unchecking && period.extent == full_day {
                period.extent = Extent::default();
            } else if full_day_applies && !unchecking && period.has_no_extent_or_project() {
                period.extent = full_day;
            }
        }
    }

    /// Removes the period at `index`, if there is one.
    pub fn remove(&mut self, index: usize) {
        if index < self.0.len() {
            self.0.remove(index);
        }
    }

    /// Removes empty periods and sorts the rest: full day, 1st half, from–to
    /// periods by From, 2nd half. Returns, for each old period index, its new
    /// index (`None` if it was removed).
    pub fn normalize(&mut self) -> Vec<Option<usize>> {
        let kept: Vec<usize> = self
            .sorted_indices()
            .into_iter()
            .filter(|&i| !self.0[i].is_empty())
            .collect();
        let mut moved = vec![None; self.0.len()];
        for (new, &old) in kept.iter().enumerate() {
            moved[old] = Some(new);
        }
        let mut old: Vec<Option<Period>> =
            std::mem::take(&mut self.0).into_iter().map(Some).collect();
        self.0 = kept.iter().filter_map(|&i| old[i].take()).collect();
        moved
    }

    /// Returns period indices in sort order (full day, 1st half, from–to periods by
    /// From, 2nd half); periods in the same place keep their order.
    pub(in crate::domain) fn sorted_indices(&self) -> Vec<usize> {
        let mut indices: Vec<usize> = (0..self.0.len()).collect();
        indices.sort_by_key(|&i| self.0[i].sort_key());
        indices
    }

    /// Returns whether there is a gap between the from–to period at `index` and the
    /// next from–to period.
    pub fn has_implied_break_after(&self, index: usize) -> bool {
        self.implied_break_after(index).is_some()
    }

    /// Returns the implied break after the from–to period at `index`, as a break
    /// period from its end to the start of the next from–to period, if there
    /// is a gap. Part-of-day and empty periods in between are skipped.
    pub fn implied_break_after(&self, index: usize) -> Option<Period> {
        let period = self.0.get(index)?;
        let next = &self.0[self.next_from_to_period(index)?];
        match (period.to(), next.from()) {
            (Some(to), Some(from)) if from > to => Some(Period {
                extent: Extent::FromTo {
                    from: Some(to),
                    to: Some(from),
                },
                period_type: PeriodType::Break,
                ..Period::default()
            }),
            _ => None,
        }
    }

    /// Returns the index of the first from–to period after the period at `index`
    /// that isn't empty.
    fn next_from_to_period(&self, index: usize) -> Option<usize> {
        (index + 1..self.0.len()).find(|&i| {
            let period = &self.0[i];
            period.extent.kind() == ExtentKind::FromTo && !period.is_empty()
        })
    }
}
