//! The app's facts of each non-working period type: its checkbox, Alt key
//! and emoji.

use super::Field;
use crate::domain::PeriodType;

/// A non-working period type: one that has a checkbox. Only this module
/// builds one, so Work can't have a checkbox.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NonWorkingType(PeriodType);

impl NonWorkingType {
    /// Returns the period type.
    pub fn period_type(self) -> PeriodType {
        self.0
    }

    /// Returns `period_type` as a non-working type; `None` for Work.
    pub fn of(period_type: PeriodType) -> Option<Self> {
        find_view(|view| view.non_working_type.0 == period_type).map(|view| view.non_working_type)
    }
}

/// The app facts of a non-working period type.
pub(super) struct PeriodTypeView {
    pub non_working_type: NonWorkingType,
    /// With Alt, toggles the period type.
    pub alt_key: char,
    /// The checkbox's column header and the period and day indicator.
    pub emoji: &'static str,
}

/// Every non-working period type, in the order of their checkboxes (after
/// Notes, in Tab order and on screen). Work has no checkbox.
///
/// Adding a period type takes an entry here, after the domain's table in
/// `domain::period_type`; the Help window's Alt-key line is written by hand.
pub(super) const PERIOD_TYPE_VIEWS: [PeriodTypeView; 5] = [
    PeriodTypeView {
        non_working_type: NonWorkingType(PeriodType::Break),
        alt_key: 'b',
        emoji: "☕",
    },
    PeriodTypeView {
        non_working_type: NonWorkingType(PeriodType::Free),
        alt_key: 'f',
        emoji: "🆓",
    },
    PeriodTypeView {
        non_working_type: NonWorkingType(PeriodType::Vacation),
        alt_key: 'v',
        emoji: "🏖️",
    },
    PeriodTypeView {
        non_working_type: NonWorkingType(PeriodType::Sick),
        alt_key: 's',
        emoji: "🤒",
    },
    PeriodTypeView {
        non_working_type: NonWorkingType(PeriodType::Holiday),
        alt_key: 'h',
        emoji: "🎄",
    },
];

/// Returns the checkbox of each period type view, in the same order.
pub(super) const fn checkboxes() -> [Field; PERIOD_TYPE_VIEWS.len()] {
    // A loop with mutation, as iterators aren't available in a const fn.
    let mut fields = [Field::From; PERIOD_TYPE_VIEWS.len()];
    let mut index = 0;
    while index < fields.len() {
        fields[index] = Field::Checkbox(PERIOD_TYPE_VIEWS[index].non_working_type);
        index += 1;
    }
    fields
}

/// Returns the first period type view that matches `predicate`.
fn find_view(predicate: impl Fn(&PeriodTypeView) -> bool) -> Option<&'static PeriodTypeView> {
    PERIOD_TYPE_VIEWS.iter().find(|view| predicate(view))
}

/// Returns the period type that Alt and `key` toggle, if any.
pub(super) fn of_alt_key(key: char) -> Option<PeriodType> {
    find_view(|view| view.alt_key == key).map(|view| view.non_working_type.0)
}

/// Returns the emoji of `period_type`; blank, two cells wide, for Work.
pub(super) fn emoji(period_type: PeriodType) -> &'static str {
    find_view(|view| view.non_working_type.0 == period_type).map_or("  ", |view| view.emoji)
}
