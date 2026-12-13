//! What has focus in the right panel: the day note or a field of a period.

use super::{
    NonWorkingType,
    keys::one_line,
    period_types::{PERIOD_TYPE_VIEWS, checkboxes},
};
use crate::domain::{ExtentKind, Period, PeriodType, TimeOfDay};

/// Which way focus moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Direction {
    Backward,
    Forward,
}

/// A focusable field of a period, in Tab order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    From,
    To,
    /// Shown instead of From and To in a period with a part of day.
    PartOfDay,
    Project,
    Notes,
    /// The checkbox of a non-working period type.
    Checkbox(NonWorkingType),
}

impl Field {
    /// The fields before the checkboxes, in Tab order.
    const LEADING_FIELDS: [Field; 5] = [
        Field::From,
        Field::To,
        Field::PartOfDay,
        Field::Project,
        Field::Notes,
    ];
    /// The first field in Tab order.
    pub(super) const FIRST: Field = Field::LEADING_FIELDS[0];
    /// The last field in Tab order.
    pub(super) const LAST: Field = Field::CHECKBOXES[Field::CHECKBOXES.len() - 1];

    /// Returns all fields in Tab order, which is their order on screen; a
    /// period has either From and To or the part-of-day field.
    fn all() -> impl Iterator<Item = Field> {
        Self::LEADING_FIELDS.into_iter().chain(Self::CHECKBOXES)
    }

    /// Returns the fields of a period whose extent is of `kind`, in Tab order: From
    /// and To, or the part-of-day field instead.
    fn of_period(kind: ExtentKind) -> Vec<Field> {
        Self::all()
            .filter(|&field| field.in_period(kind) == field)
            .collect()
    }

    /// Returns the field taking this one's place in a period whose extent is of
    /// `kind`: the part-of-day field stands for both From and To, and From
    /// for the part-of-day field.
    pub(super) fn in_period(self, kind: ExtentKind) -> Field {
        match (self, kind) {
            (Field::From | Field::To, ExtentKind::PartOfDay) => Field::PartOfDay,
            (Field::PartOfDay, ExtentKind::FromTo) => Field::From,
            _ => self,
        }
    }

    /// Returns the next or previous field, in `direction`, of a period whose extent
    /// is of `kind`; `None` at its last or first field.
    pub(super) fn neighbor(self, kind: ExtentKind, direction: Direction) -> Option<Field> {
        let fields = Self::of_period(kind);
        let index = fields.iter().position(|&f| f == self)?;
        let neighbor = match direction {
            Direction::Forward => Some(index + 1),
            Direction::Backward => index.checked_sub(1),
        };
        neighbor.and_then(|i| fields.get(i).copied())
    }

    /// Returns whether this is From or To, which take times typed as HHMM.
    fn is_time(self) -> bool {
        matches!(self, Field::From | Field::To)
    }

    /// The period-type checkboxes, in Tab order.
    pub const CHECKBOXES: [Field; PERIOD_TYPE_VIEWS.len()] = checkboxes();

    /// Returns the period type a checkbox field stands for.
    pub fn period_type(self) -> Option<PeriodType> {
        match self {
            Field::Checkbox(non_working_type) => Some(non_working_type.period_type()),
            Field::From | Field::To | Field::PartOfDay | Field::Project | Field::Notes => None,
        }
    }

    /// Returns the checkbox of `period_type`; `None` for Work, which has none.
    pub fn checkbox(period_type: PeriodType) -> Option<Field> {
        NonWorkingType::of(period_type).map(Field::Checkbox)
    }

    /// Fields that take typed text: every field that isn't a checkbox or the
    /// part-of-day field.
    fn takes_text(self) -> bool {
        self.period_type().is_none() && self != Field::PartOfDay
    }

    /// Returns this input field's value in `period`, as it is shown; `None` for
    /// checkboxes and empty values.
    pub(super) fn text_in(self, period: &Period) -> Option<String> {
        match self {
            Field::From => period.from().map(TimeOfDay::format_hhmm),
            Field::To => period.to().map(TimeOfDay::format_hhmm),
            Field::Project => period.project.clone(),
            Field::Notes => period.notes.clone(),
            Field::PartOfDay | Field::Checkbox(_) => None,
        }
    }
}

/// The focused field of the focused period in the right panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldFocus {
    pub period: usize,
    pub field: Field,
}

/// What has focus in the right panel: the day note or a field of a period.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    /// The day note, below the last period.
    DayNote,
    Period(FieldFocus),
}

impl Focus {
    /// From of the first period: the focus after switching days.
    pub(super) const START: Focus = Focus::Period(FieldFocus {
        period: 0,
        field: Field::FIRST,
    });

    /// Returns the focused field of a period; `None` on the day note.
    pub fn field(self) -> Option<Field> {
        match self {
            Focus::DayNote => None,
            Focus::Period(focus) => Some(focus.field),
        }
    }

    /// Returns the index of the focused period; `None` on the day note.
    pub fn period(self) -> Option<usize> {
        match self {
            Focus::DayNote => None,
            Focus::Period(focus) => Some(focus.period),
        }
    }

    /// Returns the focused checkbox, as its period and period type; `None` on input
    /// fields.
    pub(super) fn checkbox(self) -> Option<(usize, PeriodType)> {
        match self {
            Focus::Period(focus) => focus.field.period_type().map(|t| (focus.period, t)),
            Focus::DayNote => None,
        }
    }

    /// Returns whether the focus is on From or To, which take times typed as HHMM.
    pub(super) fn is_time(self) -> bool {
        self.field().is_some_and(Field::is_time)
    }

    /// Returns whether the focus is on an input field: the day note or a period
    /// field that isn't a checkbox.
    pub(super) fn takes_text(self) -> bool {
        self.field().is_none_or(Field::takes_text)
    }

    /// Returns the value a pasted text gives this input field: a time becomes `HHMM`,
    /// other fields get the text on one line. `None` for an invalid time.
    pub(super) fn pasted_value(self, text: &str) -> Option<String> {
        if self.is_time() {
            TimeOfDay::parse_pasted(text).map(TimeOfDay::format_hhmm)
        } else {
            Some(one_line(text))
        }
    }

    /// Returns whether typing `c` adds it to an active input of `len` characters:
    /// time fields take at most four digits, other input fields anything.
    pub(super) fn accepts(self, c: char, len: usize) -> bool {
        self.takes_text() && (!self.is_time() || (c.is_ascii_digit() && len < 4))
    }
}
