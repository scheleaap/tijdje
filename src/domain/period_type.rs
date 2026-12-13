//! The period types and absences, defined in one table.

/// The type of a period: work, or the kind of non-working time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PeriodType {
    #[default]
    Work,
    Break,
    /// Time taken off from overtime: not worked time, and not an absence.
    Free,
    Vacation,
    Sick,
    Holiday,
}

/// A vacation, sick or holiday period's kind, in the priority shown in the left panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Absence {
    Sick,
    Vacation,
    Holiday,
}

/// The domain facts of a period type.
struct PeriodTypeDefinition {
    period_type: PeriodType,
    /// The `type:` value in the timesheet file, also its name in messages.
    name: &'static str,
    absence: Option<Absence>,
}

/// Every period type, in the order of `PeriodType`.
///
/// Adding a period type takes a `PeriodType` variant, an entry here (and,
/// for an absence, an `Absence` variant and a place in `Absence::ALL`), the
/// type in the list in the test `every_period_type_is_defined_once`, and an
/// entry in the app's table in `app::period_types`.
const PERIOD_TYPE_DEFINITIONS: [PeriodTypeDefinition; 6] = [
    PeriodTypeDefinition {
        period_type: PeriodType::Work,
        name: "work",
        absence: None,
    },
    PeriodTypeDefinition {
        period_type: PeriodType::Break,
        name: "break",
        absence: None,
    },
    PeriodTypeDefinition {
        period_type: PeriodType::Free,
        name: "free",
        absence: None,
    },
    PeriodTypeDefinition {
        period_type: PeriodType::Vacation,
        name: "vacation",
        absence: Some(Absence::Vacation),
    },
    PeriodTypeDefinition {
        period_type: PeriodType::Sick,
        name: "sick",
        absence: Some(Absence::Sick),
    },
    PeriodTypeDefinition {
        period_type: PeriodType::Holiday,
        name: "holiday",
        absence: Some(Absence::Holiday),
    },
];

/// Returns the first period type definition that matches `predicate`.
fn find_definition(
    predicate: impl Fn(&PeriodTypeDefinition) -> bool,
) -> Option<&'static PeriodTypeDefinition> {
    PERIOD_TYPE_DEFINITIONS
        .iter()
        .find(|definition| predicate(definition))
}

impl From<Absence> for PeriodType {
    fn from(absence: Absence) -> Self {
        find_definition(|definition| definition.absence == Some(absence))
            .map(|definition| definition.period_type)
            .expect("every absence has a period type")
    }
}

impl Absence {
    /// Every absence, in the priority shown in the left panel.
    pub const ALL: [Absence; 3] = [Absence::Sick, Absence::Vacation, Absence::Holiday];

    /// Returns the absence's name in messages, e.g. "sick" in "More than one
    /// sick period".
    pub fn name(self) -> &'static str {
        PeriodType::from(self).name()
    }
}

impl PeriodType {
    /// Returns every period type, in declaration order.
    pub fn all() -> impl Iterator<Item = PeriodType> {
        PERIOD_TYPE_DEFINITIONS
            .iter()
            .map(|definition| definition.period_type)
    }

    /// Returns the period type stored as `name`, if any.
    pub fn from_name(name: &str) -> Option<PeriodType> {
        find_definition(|definition| definition.name == name)
            .map(|definition| definition.period_type)
    }

    /// Returns the period type's stored name, e.g. "break".
    pub fn name(self) -> &'static str {
        self.definition().name
    }

    /// Returns whether this is a work period (as opposed to a non-working period).
    pub fn is_working(self) -> bool {
        self == PeriodType::Work
    }

    /// Returns the absence this period type stands for, if any.
    pub fn absence(self) -> Option<Absence> {
        self.definition().absence
    }

    fn definition(self) -> &'static PeriodTypeDefinition {
        find_definition(|definition| definition.period_type == self)
            .expect("every period type has a definition")
    }
}
