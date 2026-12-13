//! Reading, writing and clearing the field at a focus: maps a focus to the
//! matching part of a day. Reads the stored day, not the shown one.

use super::field_editor::FieldValue;
use crate::app::focus::{Field, Focus};
use crate::domain::{Day, PeriodType};

/// Returns the input field's value at `focus`, as it is shown; "" for checkboxes and
/// empty values.
pub(super) fn text(day: &Day, focus: Focus) -> String {
    match focus {
        Focus::DayNote => day.day_note.clone(),
        Focus::Period(focus) => day
            .periods
            .get(focus.period)
            .and_then(|period| focus.field.text_in(period)),
    }
    .unwrap_or_default()
}

/// Writes an accepted value into the field at `focus`.
pub(super) fn write(day: &mut Day, focus: Focus, value: FieldValue) {
    match (focus, value) {
        (Focus::DayNote, FieldValue::Text(text)) => day.set_day_note(&text),
        (Focus::DayNote, FieldValue::Time(_)) => {}
        (Focus::Period(focus), value) => day.edit_as_shown(|periods| {
            let index = focus.period;
            match (focus.field, value) {
                (Field::From, FieldValue::Time(time)) => periods.set_from(index, time),
                (Field::To, FieldValue::Time(time)) => periods.set_to(index, time),
                (Field::Project, FieldValue::Text(text)) => periods.set_project(index, &text),
                (Field::Notes, FieldValue::Text(text)) => periods.set_notes(index, &text),
                _ => {}
            }
        }),
    }
}

/// What Del does on the field at a focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Clearing {
    /// Switches the part of day of the period at this index back to from–to.
    ResetExtent(usize),
    /// Unchecks the checked period type of the period at this index.
    Uncheck(usize, PeriodType),
    /// Empties the input field.
    Empty,
    /// Nothing to clear: an unchecked checkbox.
    Nothing,
}

/// Returns what Del does on the field at `focus`: empties an input field, unchecks a
/// checked checkbox or switches a part of day back to from–to.
pub(super) fn clearing(day: &Day, focus: Focus) -> Clearing {
    if let Focus::Period(field_focus) = focus
        && field_focus.field == Field::PartOfDay
    {
        return Clearing::ResetExtent(field_focus.period);
    }
    match focus.checkbox() {
        Some((index, period_type)) => {
            let checked = day
                .periods
                .get(index)
                .is_some_and(|period| period.period_type == period_type);
            if checked {
                Clearing::Uncheck(index, period_type)
            } else {
                Clearing::Nothing
            }
        }
        None => Clearing::Empty,
    }
}
