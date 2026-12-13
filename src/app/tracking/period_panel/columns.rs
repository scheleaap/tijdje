//! The period columns: where each starts in a row, the header, and how
//! values look in them.

use ratatui::{Frame, layout::Rect, widgets::Paragraph};

use crate::app::render::style::{HEADER, fit};
use crate::app::{
    Field,
    period_types::{self, PERIOD_TYPE_VIEWS},
};
use crate::domain::{Day, Period, PeriodIndicator, PeriodType, TimeOfDay};

const GAP: usize = 1;
const WARNING_WIDTH: usize = 2;
/// The width of From and To: `HHMM`.
pub(super) const TIME_WIDTH: usize = 4;
/// The part-of-day field covers From, the gap and To.
pub(super) const PART_OF_DAY_WIDTH: usize = TIME_WIDTH + GAP + TIME_WIDTH;
/// Durations are right-aligned in this width, so `42m` lines up with `1h55m`.
pub(super) const DURATION_WIDTH: usize = 8;
/// The width of Project.
pub(super) const PROJECT_WIDTH: usize = 10;
const CHECKBOX_WIDTH: usize = 3;
const FROM_X: usize = WARNING_WIDTH + GAP;
const TO_X: usize = FROM_X + TIME_WIDTH + GAP;
const DURATION_X: usize = TO_X + TIME_WIDTH + GAP;
const PROJECT_X: usize = DURATION_X + DURATION_WIDTH + GAP;
/// Where Notes starts in a period row.
pub(super) const NOTES_X: usize = PROJECT_X + PROJECT_WIDTH + GAP;
/// The checkboxes after Notes, each after a gap; their position depends on
/// the width of Notes, which takes the rest of the row.
pub(super) const CHECKBOXES_WIDTH: usize = Field::CHECKBOXES.len() * (GAP + CHECKBOX_WIDTH);

/// Returns where an input field starts in a period row, and how wide it is; `None` for checkboxes.
pub(super) fn text_field_geometry(field: Field, notes_width: usize) -> Option<(usize, usize)> {
    match field {
        Field::From => Some((FROM_X, TIME_WIDTH)),
        Field::To => Some((TO_X, TIME_WIDTH)),
        Field::Project => Some((PROJECT_X, PROJECT_WIDTH)),
        Field::Notes => Some((NOTES_X, notes_width)),
        Field::PartOfDay | Field::Checkbox(_) => None,
    }
}

/// Draws the period column headers: From, To, Duration, Project, Notes and the
/// checkbox emoji, with Notes `notes_width` cells wide.
pub(super) fn render_period_header(frame: &mut Frame, area: Rect, notes_width: usize) {
    let checkbox_headers: String = PERIOD_TYPE_VIEWS
        .iter()
        .map(|view| format!(" {} ", view.emoji))
        .collect();
    let header_text = plain_period_row(
        None,
        ["From", "To", "Duration", "Project"],
        &fit("Notes", notes_width),
        &checkbox_headers,
    );
    frame.render_widget(Paragraph::new(header_text).style(HEADER), area);
}

/// Returns a period row as plain text, for the header and implied breaks: the
/// indicator, `[from, to, duration, project]`, `notes` (already as wide as
/// the Notes field) and the checkbox columns.
pub(super) fn plain_period_row(
    indicator: Option<PeriodIndicator>,
    columns: [&str; 4],
    notes: &str,
    checkboxes: &str,
) -> String {
    let [from, to, duration, project] = columns;
    // Already `WARNING_WIDTH` cells wide; `{:<}` would pad by characters.
    let indicator = indicator_emoji(indicator);
    format!(
        "{indicator} {from:<TIME_WIDTH$} {to:<TIME_WIDTH$} {duration:<DURATION_WIDTH$} {project:<PROJECT_WIDTH$} {notes}{checkboxes}"
    )
}

/// Returns the indicator left of From.
pub(super) fn indicator_emoji(indicator: Option<PeriodIndicator>) -> &'static str {
    match indicator {
        Some(PeriodIndicator::ConsistencyFailure) => "⚠️",
        Some(PeriodIndicator::PeriodWarning) => "❗",
        Some(PeriodIndicator::NonWorking(period_type)) => period_types::emoji(period_type),
        None => "  ",
    }
}

/// Returns a checkbox's content: a check mark when checked; the box itself is its background.
pub(super) fn checkbox(field: Field, period_type: PeriodType) -> &'static str {
    if field.period_type() == Some(period_type) {
        " ✓ "
    } else {
        "   "
    }
}

/// Returns `time` as `HHMM`; empty for `None`.
pub(super) fn format_time(time: Option<TimeOfDay>) -> String {
    time.map(TimeOfDay::format_hhmm).unwrap_or_default()
}

/// Returns the duration of `period` on `day`, right-aligned with the other
/// durations; empty while it has no duration.
pub(super) fn format_duration(day: &Day, period: &Period) -> String {
    day.duration_of(period)
        .map(|duration| format!("{:>DURATION_WIDTH$}", duration.format_duration()))
        .unwrap_or_default()
}
