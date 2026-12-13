//! Period operations of the Tracking screen and where focus goes after them.
//! They run inside an accepted change, so undo records them.

use crate::app::focus::{Field, FieldFocus, Focus};
use crate::domain::{Day, Extent, ExtentKind, Period, Periods};

/// Switches the period at `period` to `extent`: a part of day, or from–to
/// with empty times (only if it has a part of day). Returns the focus after
/// it: the part-of-day field, or From after switching from a part of day to
/// from–to; `None` if focus stays.
pub(super) fn switch_extent(periods: &mut Periods, period: usize, extent: Extent) -> Option<Focus> {
    let had_part_of_day = periods
        .get(period)
        .is_some_and(|p| p.extent.kind() == ExtentKind::PartOfDay);
    periods.switch_extent(period, extent);
    let field = match extent.kind() {
        ExtentKind::PartOfDay => Some(Field::PartOfDay),
        ExtentKind::FromTo => had_part_of_day.then_some(Field::From),
    };
    field.map(|field| Focus::Period(FieldFocus { period, field }))
}

/// Adds a period after the last one; returns the focus on its From. Does
/// nothing on the empty period of a day without periods (`Ok(None)`), and
/// refuses while the last period is still open (without To, which includes
/// an empty last period).
pub(super) fn add_after_the_last(day: &mut Day) -> Result<Option<Focus>, &'static str> {
    if day.shows_empty_period() {
        return Ok(None);
    }
    if day.periods.last().is_some_and(Period::is_open) {
        return Err("The last period is still open");
    }
    let period = day.edit_as_shown(Periods::add);
    Ok(Some(Focus::Period(FieldFocus {
        period,
        field: Field::From,
    })))
}

/// Deletes the focused period; returns the focus on the same field of the
/// period taking its place. After deleting the only period, the day shows an
/// empty period, with focus on its From.
pub(super) fn delete(periods: &mut Periods, focus: FieldFocus) -> Focus {
    periods.remove(focus.period);
    match periods.len() {
        0 => Focus::START,
        count => Focus::Period(FieldFocus {
            period: focus.period.min(count - 1),
            field: focus.field,
        }),
    }
}
