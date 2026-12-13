//! The period list: periods, implied breaks and the empty rows between them.

use jiff::civil::Date;
use ratatui::text::{Line, Span};

use super::{
    PeriodPanelAreas,
    active_input_text::ActiveInputText,
    columns::{
        DURATION_WIDTH, PART_OF_DAY_WIDTH, PROJECT_WIDTH, TIME_WIDTH, checkbox, format_duration,
        format_time, indicator_emoji, plain_period_row,
    },
};
use crate::app::{
    Field, FieldFocus, Focus,
    render::style::{FIELD, FOCUSED_FIELD, HIGHLIGHTED, fit},
    tracking::TrackingScreen,
};
use crate::domain::{Day, Extent, PeriodIndicator, PeriodType};

/// A row in the right panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PeriodRow {
    Period(usize),
    /// The implied break after the period with this index.
    ImpliedBreak(usize),
    Blank,
}

/// Returns the row on which the period with this index is shown.
pub(super) fn row_of(rows: &[PeriodRow], period: usize) -> Option<usize> {
    rows.iter()
        .position(|&row| row == PeriodRow::Period(period))
}

/// Returns the right panel's rows: periods separated by empty rows, with implied
/// breaks as rows of their own.
pub(super) fn period_rows(day: &Day) -> Vec<PeriodRow> {
    let mut rows = Vec::new();
    for index in 0..day.periods.len() {
        if index > 0 {
            rows.push(PeriodRow::Blank);
        }
        rows.push(PeriodRow::Period(index));
        if day.periods.has_implied_break_after(index) {
            rows.extend([PeriodRow::Blank, PeriodRow::ImpliedBreak(index)]);
        }
    }
    rows
}

impl TrackingScreen {
    /// Returns the visible rows of the period list, from row `first` on: periods,
    /// implied breaks and the empty rows between them.
    pub(super) fn period_list_lines<'a>(
        &self,
        day: &'a Day,
        rows: &[PeriodRow],
        first: usize,
        areas: &PeriodPanelAreas,
        active_input_text: Option<&ActiveInputText>,
        today: Date,
    ) -> Vec<Line<'a>> {
        let indicators = day.period_indicators(self.selected_day(), today);
        rows.iter()
            .skip(first)
            .take(usize::from(areas.list.height))
            .map(|&row| match row {
                PeriodRow::Blank => Line::raw(""),
                PeriodRow::ImpliedBreak(after) => implied_break_line(day, after, areas.notes_width),
                PeriodRow::Period(index) => {
                    let mut line = self.period_line(
                        day,
                        index,
                        indicators[index],
                        areas.notes_width,
                        active_input_text,
                    );
                    if self.highlighted.contains(&index) {
                        for span in &mut line.spans {
                            span.style = HIGHLIGHTED;
                        }
                    }
                    line
                }
            })
            .collect()
    }

    /// Returns the row of the period at `index` of `day`, showing
    /// `active_input_text` in its focused input field while editing.
    fn period_line<'a>(
        &self,
        day: &'a Day,
        index: usize,
        indicator: Option<PeriodIndicator>,
        notes_width: usize,
        active_input_text: Option<&ActiveInputText>,
    ) -> Line<'a> {
        let period = &day.periods[index];
        let fields = PeriodFields {
            screen: self,
            index,
            active_input_text,
        };
        let mut spans = vec![Span::raw(indicator_emoji(indicator)), gap()];
        spans.extend(fields.extent(period.extent));
        spans.extend([
            gap(),
            Span::raw(format!("{:<DURATION_WIDTH$}", format_duration(day, period))),
            gap(),
        ]);
        spans.extend(fields.text(
            Field::Project,
            period.project.as_deref().unwrap_or_default(),
            PROJECT_WIDTH,
        ));
        spans.push(gap());
        spans.extend(fields.text(
            Field::Notes,
            period.notes.as_deref().unwrap_or_default(),
            notes_width,
        ));
        spans.extend(fields.checkboxes(period.period_type));
        Line::from(spans)
    }

    fn is_focused(&self, period: usize, field: Field) -> bool {
        self.focus() == Focus::Period(FieldFocus { period, field })
    }
}

/// The fields of the period at `index` as `screen` shows them.
struct PeriodFields<'s> {
    screen: &'s TrackingScreen,
    index: usize,
    /// The active input, shown in the focused input field while editing.
    active_input_text: Option<&'s ActiveInputText>,
}

impl PeriodFields<'_> {
    /// Returns the spans of the input field `field` showing `text` in `width`
    /// cells, or the active input while it has focus and is being edited.
    fn text(&self, field: Field, text: &str, width: usize) -> Vec<Span<'static>> {
        match (
            self.screen.is_focused(self.index, field),
            self.active_input_text,
        ) {
            (true, Some(active_input)) => active_input.spans(width),
            (true, None) => vec![Span::styled(fit(text, width), FOCUSED_FIELD)],
            (false, _) => vec![Span::styled(fit(text, width), FIELD)],
        }
    }

    /// Returns the spans of the part-of-day field, or of From and To.
    fn extent(&self, extent: Extent) -> Vec<Span<'static>> {
        match extent {
            Extent::PartOfDay(part_of_day) => {
                self.text(Field::PartOfDay, part_of_day.label(), PART_OF_DAY_WIDTH)
            }
            Extent::FromTo { from, to } => [
                self.text(Field::From, &format_time(from), TIME_WIDTH),
                vec![gap()],
                self.text(Field::To, &format_time(to), TIME_WIDTH),
            ]
            .concat(),
        }
    }

    /// Returns the spans of the checkboxes for `period_type`, each after a gap.
    fn checkboxes(&self, period_type: PeriodType) -> Vec<Span<'static>> {
        Field::CHECKBOXES
            .into_iter()
            .flat_map(|field| {
                let style = if self.screen.is_focused(self.index, field) {
                    FOCUSED_FIELD
                } else {
                    FIELD
                };
                [gap(), Span::styled(checkbox(field, period_type), style)]
            })
            .collect()
    }
}

/// Returns the gap between two fields of a period row.
fn gap() -> Span<'static> {
    Span::raw(" ")
}

/// Returns an implied break as plain text: from the end of one period to the start
/// of the next, with the break indicator, empty Notes `notes_width` cells
/// wide and Break checked.
fn implied_break_line(day: &Day, after: usize, notes_width: usize) -> Line<'static> {
    let Some(implied) = day.periods.implied_break_after(after) else {
        return Line::raw("");
    };
    let checkboxes: String = Field::CHECKBOXES
        .iter()
        .map(|&field| format!(" {}", checkbox(field, implied.period_type)))
        .collect();
    Line::raw(plain_period_row(
        Some(PeriodIndicator::NonWorking(implied.period_type)),
        [
            &format_time(implied.from()),
            &format_time(implied.to()),
            &format_duration(day, &implied),
            "",
        ],
        &fit("", notes_width),
        &checkboxes,
    ))
}
