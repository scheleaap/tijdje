mod common;

use common::{day, period};
use jiff::civil::{Date, date};
use tijdje::domain::{Period, PeriodType::Work, Timesheet};

const MONDAY: Date = date(2026, 11, 9);
const TUESDAY: Date = date(2026, 11, 10);

#[test]
fn tidying_all_days_sorts_every_day_removes_empty_periods_and_reports_the_moves_on_one_day() {
    // Given
    let mut t = Timesheet::default();
    t.set_day(
        MONDAY,
        day(vec![
            period(1300, Some(1400), Work),
            Period::default(),
            period(900, Some(1000), Work),
        ]),
    );
    t.set_day(
        TUESDAY,
        day(vec![
            Period::default(),
            period(1100, Some(1200), Work),
            period(800, Some(900), Work),
        ]),
    );

    // When
    let moved = t.tidy_all_days(MONDAY);

    // Then
    assert_eq!(
        *t.day(MONDAY).periods,
        [
            period(900, Some(1000), Work),
            period(1300, Some(1400), Work)
        ]
    );
    assert_eq!(
        *t.day(TUESDAY).periods,
        [period(800, Some(900), Work), period(1100, Some(1200), Work)]
    );
    assert_eq!(moved, vec![Some(1), None, Some(0)]);
}
