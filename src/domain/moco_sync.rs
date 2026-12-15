//! The rules of a Moco sync: which days it covers and which of them differ
//! between Tijdje's worked time and Moco's booked time.

use jiff::{ToSpan, civil::Date};

use super::{Day, Minutes, Seconds, Timesheet, calendar};

/// Which days around the selected day a Moco sync covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncRangeKind {
    /// The selected day only.
    Day,
    /// Monday to Friday of the selected day's week.
    Week,
    /// The weekdays of the selected day's calendar month.
    Month,
}

/// The days a Moco sync covers: the weekdays from `first` to `last`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyncRange {
    /// The first day, which may fall on a weekend.
    pub first: Date,
    /// The last day, which may fall on a weekend.
    pub last: Date,
}

impl SyncRange {
    /// Returns the sync range of `kind` around `selected`: that day, Monday
    /// to Friday of its week, or the weekdays of its month. Future days are
    /// included.
    pub fn new(selected: Date, kind: SyncRangeKind) -> Self {
        match kind {
            SyncRangeKind::Day => Self {
                first: selected,
                last: selected,
            },
            SyncRangeKind::Week => {
                let monday = selected
                    .checked_sub(i64::from(selected.weekday().to_monday_zero_offset()).days())
                    .expect("date stays within jiff's supported range");
                Self {
                    first: monday,
                    last: monday
                        .checked_add(4.days())
                        .expect("date stays within jiff's supported range"),
                }
            }
            SyncRangeKind::Month => Self {
                first: selected.first_of_month(),
                last: selected.last_of_month(),
            },
        }
    }

    /// Returns the weekdays of the range, in order.
    pub fn days(self) -> impl Iterator<Item = Date> {
        std::iter::successors(Some(calendar::weekday_on_or_after(self.first)), |&day| {
            Some(calendar::next_weekday(day))
        })
        .take_while(move |&day| day <= self.last)
    }
}

/// The only project a Moco sync covers, for now.
pub const SYNCED_PROJECT: &str = "Otto";

/// Moco's ID of an activity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ActivityId(pub u64);

impl std::fmt::Display for ActivityId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

/// A Moco activity on the synced project's task, as far as the domain needs
/// it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BookedActivity {
    /// Moco's ID of the activity.
    pub id: ActivityId,
    /// The day the activity is booked on.
    pub date: Date,
    /// The activity's duration.
    pub seconds: Seconds,
}

/// How a day of the sync range compares between Tijdje and Moco, if it
/// needs attention.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DayComparison {
    /// The worked time on the synced project differs from the booked time.
    Differs {
        /// The worked time on the synced project, in Tijdje.
        worked: Minutes,
        /// The booked time, in Moco.
        booked: Seconds,
    },
    /// The day's worked time can't be trusted, for `reason`; it is never
    /// synced.
    Excluded {
        /// Why the day's worked time can't be trusted, e.g. its
        /// consistency failure.
        reason: String,
    },
}

/// A day of the sync range that needs attention: a sync difference or an
/// excluded day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComparedDay {
    /// The day.
    pub date: Date,
    /// How it compares, and why it needs attention.
    pub comparison: DayComparison,
}

impl ComparedDay {
    /// Returns whether the day is a sync difference, i.e. not excluded.
    pub fn is_sync_difference(&self) -> bool {
        matches!(self.comparison, DayComparison::Differs { .. })
    }
}

/// Returns the days of `range` whose worked time on [`SYNCED_PROJECT`] in
/// `timesheet` differs from their time booked in `booked`, to the second,
/// and the days excluded for a consistency failure or an open
/// period; in date order. Activities outside the range are ignored.
pub fn compare_with_moco(
    timesheet: &Timesheet,
    range: SyncRange,
    booked: &[BookedActivity],
    today: Date,
) -> Vec<ComparedDay> {
    range
        .days()
        .filter_map(|date| {
            compare_day(timesheet.day(date), date, booked, today)
                .map(|comparison| ComparedDay { date, comparison })
        })
        .collect()
}

/// Returns how `day` on `date` compares with its activities in `booked`;
/// `None` if they agree.
fn compare_day(
    day: &Day,
    date: Date,
    booked: &[BookedActivity],
    today: Date,
) -> Option<DayComparison> {
    match exclusion_reason(day, date, today) {
        Some(reason) => Some(DayComparison::Excluded { reason }),
        None => {
            let worked = day.worked_time_on_project(SYNCED_PROJECT);
            let booked = booked_time_on(booked, date);
            (Seconds::from(worked) != booked).then_some(DayComparison::Differs { worked, booked })
        }
    }
}

/// Returns why the worked time of `day` on `date` can't be synced: its
/// consistency failure, or an open period (which passes the check on
/// `today`).
fn exclusion_reason(day: &Day, date: Date, today: Date) -> Option<String> {
    day.check(date, today)
        .map(|problem| problem.message)
        .or_else(|| {
            day.open_period()
                .map(|period| format!("Open period {}", period.label()))
        })
}

/// Returns the total duration of the activities in `booked` on `date`.
fn booked_time_on(booked: &[BookedActivity], date: Date) -> Seconds {
    booked
        .iter()
        .filter(|activity| activity.date == date)
        .map(|activity| activity.seconds)
        .sum()
}

/// A write to Moco that a reconcile decides on, for one activity on the
/// synced project's task.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivityWrite {
    /// Creates an activity on `date` lasting `seconds`, without a
    /// description.
    Create {
        /// The day to book the activity on.
        date: Date,
        /// The activity's duration.
        seconds: Seconds,
    },
    /// Sets the duration of activity `id` to `seconds`; its description
    /// stays.
    Update {
        /// The activity to change.
        id: ActivityId,
        /// Its new duration.
        seconds: Seconds,
    },
    /// Deletes activity `id`.
    Delete {
        /// The activity to delete.
        id: ActivityId,
    },
}

/// Returns the writes that make the time booked on `date` equal `target`,
/// given the `booked` activities, in Moco's order; activities on other days
/// are ignored. With a target of zero, every activity on `date` is deleted;
/// without activities, one is created; otherwise the first is updated and
/// the others are deleted.
pub fn reconcile(date: Date, target: Minutes, booked: &[BookedActivity]) -> Vec<ActivityWrite> {
    let on_date: Vec<ActivityId> = booked
        .iter()
        .filter(|activity| activity.date == date)
        .map(|activity| activity.id)
        .collect();
    let seconds = Seconds::from(target);
    let deletes = |ids: &[ActivityId]| -> Vec<ActivityWrite> {
        ids.iter().map(|&id| ActivityWrite::Delete { id }).collect()
    };
    match on_date.as_slice() {
        ids if target == Minutes(0) => deletes(ids),
        [] => vec![ActivityWrite::Create { date, seconds }],
        [first, others @ ..] => std::iter::once(ActivityWrite::Update {
            id: *first,
            seconds,
        })
        .chain(deletes(others))
        .collect(),
    }
}
