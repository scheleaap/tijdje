//! The bottom line of the right panel: worked time and "Work until".

use ratatui::text::{Line, Span};

use crate::app::render::style::BOTTOM_LINE_VALUE;
use crate::domain::{Day, TimeOfDay, WORK_UNTIL_TARGET};

/// Returns the bottom line: worked time against the actual expected working time,
/// and until when to work for 8h, with the values on a cyan background.
pub(super) fn bottom_line(day: &Day) -> Line<'static> {
    let work_until = day
        .work_until()
        .map_or_else(|| "–".to_owned(), TimeOfDay::format_with_colon);
    Line::from(vec![
        Span::raw("Worked "),
        Span::styled(day.worked_time().format_duration(), BOTTOM_LINE_VALUE),
        Span::raw(" of "),
        Span::styled(
            day.actual_expected_working_time().format_duration(),
            BOTTOM_LINE_VALUE,
        ),
        Span::raw(" | Work until "),
        Span::styled(work_until, BOTTOM_LINE_VALUE),
        Span::raw(" for "),
        Span::styled(format_target(), BOTTOM_LINE_VALUE),
    ])
}

/// Returns the worked time "Work until" aims for, like `8h`: without `00m`.
fn format_target() -> String {
    let target = WORK_UNTIL_TARGET.format_duration();
    target
        .strip_suffix("00m")
        .map_or_else(|| target.clone(), str::to_owned)
}
