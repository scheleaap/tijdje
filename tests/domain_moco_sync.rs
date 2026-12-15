//! The domain of a Moco sync: the sync range, worked time on a project and
//! sync differences.

mod common;

use common::{day, period};
use jiff::civil::{Date, date};
use tijdje::domain::{
    ActivityId, ActivityWrite, BookedActivity, ComparedDay, DayComparison, Minutes, Period,
    PeriodType, Seconds, SyncRange, SyncRangeKind, Timesheet, compare_with_moco, reconcile,
};

/// The days of the sync range of `kind` around `selected`.
fn days(selected: Date, kind: SyncRangeKind) -> Vec<Date> {
    SyncRange::new(selected, kind).days().collect()
}

#[test]
fn the_selected_week_is_monday_to_friday_of_the_selected_day() {
    // When
    let days = days(date(2026, 11, 11), SyncRangeKind::Week);

    // Then
    assert_eq!(
        days,
        [9, 10, 11, 12, 13].map(|day| date(2026, 11, day)).to_vec()
    );
}

#[test]
fn the_selected_day_is_only_that_day() {
    // When
    let days = days(date(2026, 11, 11), SyncRangeKind::Day);

    // Then
    assert_eq!(days, [date(2026, 11, 11)]);
}

#[test]
fn the_selected_month_is_its_weekdays_future_days_included() {
    // Given: November 2026 starts on a Sunday and ends on a Monday
    let selected = date(2026, 11, 11);

    // When
    let days = days(selected, SyncRangeKind::Month);

    // Then
    assert_eq!(days.len(), 21);
    assert_eq!(days.first(), Some(&date(2026, 11, 2)));
    assert_eq!(days.last(), Some(&date(2026, 11, 30)));
    assert!(!days.contains(&date(2026, 11, 7)));
}

/// A work period from `from` to `to` (HHMM) on `project`.
fn work(from: u16, to: Option<u16>, project: &str) -> Period {
    Period {
        project: Some(project.to_owned()),
        ..period(from, to, PeriodType::Work)
    }
}

#[test]
fn worked_time_on_a_project_counts_only_its_work_periods_trimmed_ignoring_case() {
    // Given
    let day = day(vec![
        work(800, Some(900), "Otto"),
        work(900, Some(1000), " otto "),
        work(1000, Some(1100), "OTTO"),
        work(1100, Some(1200), "acme"),
        work(1300, Some(1330), "Ottoman"),
    ]);

    // When
    let worked = day.worked_time_on_project("Otto");

    // Then
    assert_eq!(worked, Minutes(180));
}

/// A timesheet with `days`, each a date and its periods.
fn timesheet(days: Vec<(Date, Vec<Period>)>) -> Timesheet {
    Timesheet {
        days: days
            .into_iter()
            .map(|(date, periods)| (date, day(periods)))
            .collect(),
    }
}

/// A Moco activity with `id` on `date` lasting `seconds`.
fn activity(id: u64, date: Date, seconds: i64) -> BookedActivity {
    BookedActivity {
        id: ActivityId(id),
        date,
        seconds: Seconds(seconds),
    }
}

/// Mon 9 to Fri 13 Nov 2026.
fn week() -> SyncRange {
    SyncRange::new(date(2026, 11, 11), SyncRangeKind::Week)
}

/// A day after the week.
const TODAY: Date = date(2026, 11, 16);

#[test]
fn a_sync_difference_is_a_day_whose_worked_time_differs_from_its_booked_time() {
    // Given: Mon matches, Tue is booked too little, Wed only in Moco, Thu only
    // in Tijdje, and Fri has neither
    let timesheet = timesheet(vec![
        (date(2026, 11, 9), vec![work(900, Some(1000), "Otto")]),
        (date(2026, 11, 10), vec![work(900, Some(1100), "Otto")]),
        (date(2026, 11, 12), vec![work(900, Some(1030), "otto")]),
    ]);
    let booked = [
        activity(1, date(2026, 11, 9), 1800),
        activity(2, date(2026, 11, 9), 1800),
        activity(3, date(2026, 11, 10), 3600),
        activity(4, date(2026, 11, 11), 900),
    ];

    // When
    let compared = compare_with_moco(&timesheet, week(), &booked, TODAY);

    // Then
    let differs = |day, worked, booked| ComparedDay {
        date: date(2026, 11, day),
        comparison: DayComparison::Differs {
            worked: Minutes(worked),
            booked: Seconds(booked),
        },
    };
    assert_eq!(
        compared,
        [
            differs(10, 120, 3600),
            differs(11, 0, 900),
            differs(12, 90, 0)
        ]
    );
}

#[test]
fn worked_and_booked_time_are_compared_to_the_second() {
    // Given: 1h booked as 59m59s, and 29s on a day without worked time
    let timesheet = timesheet(vec![(
        date(2026, 11, 9),
        vec![work(900, Some(1000), "Otto")],
    )]);
    let booked = [
        activity(1, date(2026, 11, 9), 3599),
        activity(2, date(2026, 11, 10), 29),
    ];

    // When
    let compared = compare_with_moco(&timesheet, week(), &booked, TODAY);

    // Then
    let differs = |day, worked, booked| ComparedDay {
        date: date(2026, 11, day),
        comparison: DayComparison::Differs {
            worked: Minutes(worked),
            booked: Seconds(booked),
        },
    };
    assert_eq!(compared, [differs(9, 60, 3599), differs(10, 0, 29)]);
}

#[test]
fn days_with_a_consistency_failure_are_excluded_with_the_reason() {
    // Given
    let timesheet = timesheet(vec![(
        date(2026, 11, 9),
        vec![
            work(900, Some(1100), "Otto"),
            work(1000, Some(1200), "acme"),
        ],
    )]);

    // When
    let compared = compare_with_moco(&timesheet, week(), &[], TODAY);

    // Then
    assert_eq!(
        compared,
        [ComparedDay {
            date: date(2026, 11, 9),
            comparison: DayComparison::Excluded {
                reason: "0900–1100 overlaps 1000–1200".to_owned()
            },
        }]
    );
    assert!(!compared[0].is_sync_difference());
}

#[test]
fn a_day_with_an_open_period_today_is_excluded_with_the_reason() {
    // Given: an open period on today passes the consistency check
    let today = date(2026, 11, 10);
    let timesheet = timesheet(vec![(today, vec![work(900, None, "acme")])]);

    // When
    let compared = compare_with_moco(&timesheet, week(), &[], today);

    // Then
    assert_eq!(
        compared,
        [ComparedDay {
            date: today,
            comparison: DayComparison::Excluded {
                reason: "Open period 0900–".to_owned()
            },
        }]
    );
}

#[test]
fn days_outside_the_range_are_ignored() {
    // Given
    let timesheet = timesheet(vec![(
        date(2026, 11, 16),
        vec![work(900, Some(1000), "Otto")],
    )]);
    let booked = [activity(1, date(2026, 11, 6), 3600)];

    // When
    let compared = compare_with_moco(&timesheet, week(), &booked, TODAY);

    // Then
    assert_eq!(compared, []);
}

#[test]
fn reconciling_to_zero_deletes_every_activity() {
    // Given
    let monday = date(2026, 11, 9);
    let booked = [activity(1, monday, 1800), activity(2, monday, 900)];

    // When
    let writes = reconcile(monday, Minutes(0), &booked);

    // Then
    assert_eq!(
        writes,
        [
            ActivityWrite::Delete { id: ActivityId(1) },
            ActivityWrite::Delete { id: ActivityId(2) }
        ]
    );
}

#[test]
fn reconciling_a_day_without_activities_creates_one_with_the_target() {
    // Given: only an activity on another day
    let booked = [activity(1, date(2026, 11, 10), 1800)];

    // When
    let writes = reconcile(date(2026, 11, 9), Minutes(90), &booked);

    // Then
    assert_eq!(
        writes,
        [ActivityWrite::Create {
            date: date(2026, 11, 9),
            seconds: Seconds(5400),
        }]
    );
}

#[test]
fn reconciling_updates_the_first_activity_and_deletes_the_others() {
    // Given
    let monday = date(2026, 11, 9);
    let booked = [
        activity(7, monday, 1800),
        activity(3, date(2026, 11, 10), 900),
        activity(5, monday, 900),
        activity(4, monday, 600),
    ];

    // When
    let writes = reconcile(monday, Minutes(75), &booked);

    // Then
    assert_eq!(
        writes,
        [
            ActivityWrite::Update {
                id: ActivityId(7),
                seconds: Seconds(4500)
            },
            ActivityWrite::Delete { id: ActivityId(5) },
            ActivityWrite::Delete { id: ActivityId(4) },
        ]
    );
}
