//! Timesheet domain: pure rules, no I/O.

pub mod calendar;
mod consistency;
mod moco_sync;
mod period_type;
mod project_suggestion;
mod time;
mod timesheet;

pub use consistency::{ConsistencyProblem, InconsistentDay};
pub use moco_sync::{
    ActivityId, ActivityWrite, BookedActivity, ComparedDay, DayComparison, SYNCED_PROJECT,
    SyncRange, SyncRangeKind, compare_with_moco, reconcile,
};
pub use period_type::{Absence, PeriodType};
pub use time::{Minutes, Seconds, TimeOfDay};
pub use timesheet::{
    Day, DayIndicator, Extent, ExtentKind, PartOfDay, Period, PeriodIndicator, Periods, Timesheet,
    WORK_UNTIL_TARGET,
};
