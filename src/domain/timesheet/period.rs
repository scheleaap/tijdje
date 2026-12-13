use super::super::{Minutes, PeriodType, TimeOfDay};

/// Periods starting before this time have an unusual time.
const EARLIEST_USUAL_START: TimeOfDay = TimeOfDay::new(6, 0).expect("valid time");
/// Periods ending after this time have an unusual time.
const LATEST_USUAL_END: TimeOfDay = TimeOfDay::new(20, 0).expect("valid time");

/// A period's extent as a share of the regular expected working time,
/// instead of From and To.
/// Ordered as sorted within a day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PartOfDay {
    FullDay,
    FirstHalf,
    SecondHalf,
}

impl PartOfDay {
    /// All parts of day, in the order of their Alt+1/2/3 keys.
    pub const ALL: [PartOfDay; 3] = [Self::FullDay, Self::FirstHalf, Self::SecondHalf];

    /// Returns the label shown instead of From and To, and used in messages.
    pub fn label(self) -> &'static str {
        match self {
            Self::FullDay => "Full day",
            Self::FirstHalf => "1st half",
            Self::SecondHalf => "2nd half",
        }
    }

    /// Returns the duration on a day with `regular` as its regular expected working
    /// time: all of it for a full day; half of it, rounded down to the
    /// minute, for the 1st half, and the rest for the 2nd half, so both
    /// halves add up to a full day.
    pub fn duration(self, regular: Minutes) -> Minutes {
        let first_half = Minutes(regular.0.div_euclid(2));
        match self {
            Self::FullDay => regular,
            Self::FirstHalf => first_half,
            Self::SecondHalf => regular - first_half,
        }
    }

    /// Returns where a period with this part of day goes when its day is sorted: the
    /// 2nd half after the from–to periods, the others before them.
    fn sort_key(self) -> SortKey {
        match self {
            Self::SecondHalf => SortKey::Trailing(self),
            Self::FullDay | Self::FirstHalf => SortKey::Leading(self),
        }
    }
}

/// Where a period goes when a day is sorted: full day, 1st half, from–to
/// periods by From, 2nd half.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum SortKey {
    Leading(PartOfDay),
    FromToPeriod(Option<TimeOfDay>),
    Trailing(PartOfDay),
}

/// How a period spans its day: from a start time to an end time, or as a
/// part of day. A period never has both.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Extent {
    /// From and To, either of which may still be empty.
    FromTo {
        from: Option<TimeOfDay>,
        to: Option<TimeOfDay>,
    },
    PartOfDay(PartOfDay),
}

impl Default for Extent {
    /// Returns a from–to extent with empty times.
    fn default() -> Self {
        Self::FromTo {
            from: None,
            to: None,
        }
    }
}

/// Whether a period has From and To or a part of day, regardless of values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ExtentKind {
    #[default]
    FromTo,
    PartOfDay,
}

impl Extent {
    /// Returns the kind of this extent: from–to or a part of day.
    pub fn kind(self) -> ExtentKind {
        match self {
            Self::FromTo { .. } => ExtentKind::FromTo,
            Self::PartOfDay(_) => ExtentKind::PartOfDay,
        }
    }
}

/// A period of a day: its extent, project, notes and period type.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Period {
    pub extent: Extent,
    pub project: Option<String>,
    pub notes: Option<String>,
    pub period_type: PeriodType,
}

impl Period {
    /// Returns whether the period is empty, i.e. has no values: no times, part of day, project or
    /// notes, and type work.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// Sets the project to `text`; empty text or only spaces is no project.
    pub fn set_project(&mut self, text: &str) {
        self.project = (!text.trim().is_empty()).then(|| text.to_owned());
    }

    /// Returns the period's times as a label, e.g. `0900–1200`, `1230–` or `–1200`;
    /// for a part-of-day period its part of day, e.g. `Full day`.
    pub fn label(&self) -> String {
        let time = |t: Option<TimeOfDay>| t.map(TimeOfDay::format_hhmm).unwrap_or_default();
        match self.extent {
            Extent::FromTo { from, to } => format!("{}–{}", time(from), time(to)),
            Extent::PartOfDay(part) => part.label().to_owned(),
        }
    }

    /// Returns the period's From; `None` while empty, and for a part-of-day period.
    pub fn from(&self) -> Option<TimeOfDay> {
        match self.extent {
            Extent::FromTo { from, .. } => from,
            Extent::PartOfDay(_) => None,
        }
    }

    /// Returns the period's To; `None` while empty, and for a part-of-day period.
    pub fn to(&self) -> Option<TimeOfDay> {
        match self.extent {
            Extent::FromTo { to, .. } => to,
            Extent::PartOfDay(_) => None,
        }
    }

    /// Returns the period's part of day; `None` for a from–to period.
    pub fn part_of_day(&self) -> Option<PartOfDay> {
        match self.extent {
            Extent::FromTo { .. } => None,
            Extent::PartOfDay(part) => Some(part),
        }
    }

    /// Returns whether the period has no times, no part of day and no project; notes
    /// don't count. Only then may checking an absence make it a full day.
    pub(super) fn has_no_extent_or_project(&self) -> bool {
        self.extent == Extent::default() && self.project.is_none()
    }

    /// Returns where the period goes when its day is sorted.
    pub(super) fn sort_key(&self) -> SortKey {
        match self.extent {
            Extent::FromTo { from, .. } => SortKey::FromToPeriod(from),
            Extent::PartOfDay(part) => part.sort_key(),
        }
    }

    /// Returns whether the period is open: it has no To yet, because it is still running. A
    /// part-of-day period is never open.
    pub fn is_open(&self) -> bool {
        matches!(self.extent, Extent::FromTo { to: None, .. })
    }

    /// Returns whether the period directly follows `previous` (its From is that
    /// period's To) with the same project, period type and notes.
    pub(super) fn needlessly_splits(&self, previous: &Period) -> bool {
        previous.to().is_some()
            && previous.to() == self.from()
            && previous.project == self.project
            && previous.period_type == self.period_type
            && previous.notes == self.notes
    }

    /// Returns whether the period starts before 06:00 or ends after 20:00.
    pub fn has_unusual_time(&self) -> bool {
        self.from().is_some_and(|from| from < EARLIEST_USUAL_START)
            || self.to().is_some_and(|to| to > LATEST_USUAL_END)
    }

    /// Returns the period's duration on a day with `regular` as its regular expected
    /// working time, or `None` while From or To of a from–to period is empty.
    pub fn duration(&self, regular: Minutes) -> Option<Minutes> {
        match self.extent {
            Extent::FromTo { from, to } => Some(to? - from?),
            Extent::PartOfDay(part) => Some(part.duration(regular)),
        }
    }
}
