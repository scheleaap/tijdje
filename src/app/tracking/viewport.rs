//! How far the day list and the period panel are scrolled.

use jiff::civil::Date;

use crate::domain::calendar;

/// The scroll state of the day list and the period panel, kept between
/// renders.
#[derive(Debug, Default)]
pub struct Viewport {
    /// `None` until the first render, and after asking for a fresh layout.
    first_day: Option<Date>,
    /// The last day the day list showed at the last render.
    last_day: Option<Date>,
    first_period_row: usize,
}

impl Viewport {
    /// Returns whether the day list, as last shown, contains `date`.
    pub fn shows_day(&self, date: Date) -> bool {
        self.first_day
            .zip(self.last_day)
            .is_some_and(|(first, last)| (first..=last).contains(&date))
    }

    /// Lays the day list out afresh around the selected day at the next
    /// render, as on startup.
    pub fn relayout_days(&mut self) {
        self.first_day = None;
    }

    /// Scrolls the period panel back to its top.
    pub fn reset_periods(&mut self) {
        self.first_period_row = 0;
    }

    /// Adjusts the first visible day so `selected` is visible in a list of
    /// `height` lines, and returns it. `line_of(first, date)` is the line on
    /// which `date` appears when the list starts at `first`.
    pub fn first_day(
        &mut self,
        selected: Date,
        height: usize,
        line_of: impl Fn(Date, Date) -> usize,
    ) -> Date {
        let mut first = self.first_day.unwrap_or_else(|| {
            let mut first = selected;
            for _ in 0..height / 3 {
                first = calendar::previous_weekday(first);
            }
            first
        });
        if first > selected {
            first = selected;
        }
        while line_of(first, selected) >= height {
            first = calendar::next_weekday(first);
        }
        self.first_day = Some(first);
        first
    }

    /// Remembers the last day the day list showed.
    pub fn showed_days_until(&mut self, last: Option<Date>) {
        self.last_day = last;
    }

    /// Adjusts the first visible row of the period list (`row_count` rows,
    /// `height` lines) so `target` is visible, and returns it.
    pub fn first_period_row(
        &mut self,
        target: Option<usize>,
        row_count: usize,
        height: usize,
    ) -> usize {
        if let Some(row) = target {
            if row < self.first_period_row {
                self.first_period_row = row;
            } else if height > 0 && row >= self.first_period_row + height {
                self.first_period_row = row + 1 - height;
            }
        }
        self.first_period_row = self.first_period_row.min(row_count.saturating_sub(1));
        self.first_period_row
    }
}
