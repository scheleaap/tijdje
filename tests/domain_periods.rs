mod common;

use common::{PROJECT, day, period};
use tijdje::domain::{Day, PeriodType::Work};

#[test]
fn setting_a_periods_project_keeps_its_text() {
    // Given
    let mut d = day(vec![period(900, Some(1200), Work)]);

    // When
    d.periods.set_project(0, " otto ");

    // Then
    assert_eq!(d.periods[0].project.as_deref(), Some(" otto "));
}

#[test]
fn a_periods_project_of_only_spaces_is_no_project() {
    for text in ["", "   "] {
        // Given
        let mut d = day(vec![period(900, Some(1200), Work)]);
        assert_eq!(d.periods[0].project.as_deref(), Some(PROJECT));

        // When
        d.periods.set_project(0, text);

        // Then
        assert_eq!(d.periods[0].project, None, "{text:?}");
    }
}

#[test]
fn setting_a_periods_notes_keeps_its_text() {
    for text in ["Meeting", " ", " x "] {
        // Given
        let mut d = day(vec![period(900, Some(1200), Work)]);

        // When
        d.periods.set_notes(0, text);

        // Then
        assert_eq!(d.periods[0].notes.as_deref(), Some(text), "{text:?}");
    }
}

#[test]
fn empty_notes_are_no_notes() {
    // Given
    let mut d = day(vec![period(900, Some(1200), Work)]);
    d.periods.set_notes(0, "Meeting");

    // When
    d.periods.set_notes(0, "");

    // Then
    assert_eq!(d.periods[0].notes, None);
}

#[test]
fn setting_the_project_or_notes_of_a_missing_period_changes_nothing() {
    // Given
    let mut d = day(vec![period(900, Some(1200), Work)]);
    let before = d.clone();

    // When
    d.periods.set_project(1, "otto");
    d.periods.set_notes(1, "Meeting");

    // Then
    assert_eq!(d, before);
}

#[test]
fn editing_a_day_without_periods_as_shown_fills_in_the_empty_period() {
    // Given
    let mut d = Day::default();

    // When
    let index = d.edit_as_shown(|periods| {
        periods.set_notes(0, "Meeting");
        periods.len()
    });

    // Then
    assert_eq!(index, 1);
    assert_eq!(d.periods.len(), 1);
    assert_eq!(d.periods[0].notes.as_deref(), Some("Meeting"));
}

#[test]
fn an_edit_as_shown_that_fills_in_nothing_leaves_a_day_without_periods() {
    // Given
    let mut d = Day::default();

    // When
    d.edit_as_shown(|periods| periods.set_notes(0, ""));

    // Then
    assert!(d.shows_empty_period());
}

#[test]
fn periods_emptied_by_an_edit_as_shown_stay_on_a_day_with_periods() {
    // Given
    let mut d = day(vec![period(900, Some(1200), Work)]);
    d.periods.set_project(0, "");

    // When
    d.edit_as_shown(|periods| periods.switch_extent(0, Default::default()));
    d.edit_as_shown(|periods| periods.set_from(0, None));
    d.edit_as_shown(|periods| periods.set_to(0, None));

    // Then
    assert_eq!(d.periods.len(), 1);
    assert!(d.periods[0].is_empty());
}
