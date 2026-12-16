//! The right panel: the selected day's periods, its day note and the
//! bottom line.

mod active_input_text;
mod bottom_line;
mod columns;
mod rows;

use jiff::civil::Date;
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    text::Span,
    widgets::{Block, Padding, Paragraph},
};

use self::{
    active_input_text::ActiveInputText,
    bottom_line::bottom_line,
    columns::{CHECKBOXES_WIDTH, NOTES_X, render_period_header, text_field_geometry},
    rows::{PeriodRow, period_rows, row_of},
};
use crate::app::render::style::{FIELD, FOCUSED_FIELD, HEADER, PANEL, fit, panel_block, to_u16};
use crate::app::{Focus, tracking::TrackingScreen};
use crate::domain::{Day, Timesheet, calendar};

/// The right panel's padding inside its frame for the day note and the
/// bottom line; the checkboxes keep the same right padding.
const PANEL_PADDING: Padding = Padding::horizontal(1);

impl TrackingScreen {
    /// Draws the period panel, the right panel, for the selected day in `area`.
    pub(in crate::app::tracking) fn render_periods(
        &mut self,
        frame: &mut Frame,
        area: Rect,
        timesheet: &Timesheet,
        today: Date,
    ) {
        let title = format!(
            " Periods: {} ",
            calendar::format_dutch_short(self.selected_day())
        );
        let block = panel_block(&title);
        let areas = PeriodPanelAreas::of(block.inner(area));
        frame.render_widget(block, area);
        render_period_header(frame, areas.header, areas.notes_width);
        frame.render_widget(
            Paragraph::new("Day note").style(HEADER),
            areas.day_note_header,
        );

        let rows = period_rows(&self.navigation.shown_day(timesheet));
        let first = self.scroll_to_focused_period(&rows, usize::from(areas.list.height));
        let active_input_text = self.place_active_input(frame, &areas, &rows, first, timesheet);
        // Looked up only now: the active input above needed `self` mutably.
        let day = self.navigation.shown_day(timesheet);
        frame.render_widget(
            self.day_note_text(
                &day,
                usize::from(areas.day_note.width),
                active_input_text.as_ref(),
            ),
            areas.day_note,
        );
        let lines = self.period_list_lines(
            &day,
            &rows,
            first,
            &areas,
            active_input_text.as_ref(),
            today,
        );
        frame.render_widget(Paragraph::new(lines).style(PANEL), areas.list);
        frame.render_widget(
            Paragraph::new(bottom_line(&day))
                .block(padded_block())
                .style(PANEL),
            areas.bottom_line,
        );
    }

    /// Returns the active input as it is shown in the focused input field, with the
    /// terminal cursor placed in it; `None` while not editing.
    fn place_active_input(
        &mut self,
        frame: &mut Frame,
        areas: &PeriodPanelAreas,
        rows: &[PeriodRow],
        first: usize,
        timesheet: &Timesheet,
    ) -> Option<ActiveInputText> {
        let focus = self.focus();
        let suggestion = self.editing.project_suggestion(focus, timesheet);
        let input = self.editing.input_mut()?;
        let (x, y, width, suggestion) = match focus {
            Focus::DayNote => (
                areas.day_note.x,
                Some(areas.day_note.y),
                usize::from(areas.day_note.width),
                None,
            ),
            Focus::Period(focus) => {
                let (x, width) =
                    text_field_geometry(focus.field, areas.notes_width).unwrap_or_default();
                let height = usize::from(areas.list.height);
                let row = row_of(rows, focus.period)
                    .and_then(|row| row.checked_sub(first))
                    .filter(|&row| row < height);
                (
                    areas.list.x + to_u16(x),
                    row.map(|row| areas.list.y + to_u16(row)),
                    width,
                    suggestion,
                )
            }
        };
        let (text, column) = input.visible(width);
        if let Some(y) = y {
            frame.set_cursor_position((x + to_u16(column), y));
        }
        Some(ActiveInputText::new(text, input.len(), suggestion, width))
    }

    /// Returns the day note as a full-width input field, showing the active input
    /// while it is being edited.
    fn day_note_text(
        &self,
        day: &Day,
        width: usize,
        active_input_text: Option<&ActiveInputText>,
    ) -> Span<'static> {
        let focused = self.focus() == Focus::DayNote;
        let (text, style) = match (active_input_text.filter(|_| focused), &day.day_note) {
            (Some(active_input), _) => (active_input.text.as_str(), FOCUSED_FIELD),
            (None, day_note) => (
                day_note.as_deref().unwrap_or_default(),
                if focused { FOCUSED_FIELD } else { FIELD },
            ),
        };
        Span::styled(fit(text, width), style)
    }

    /// Adjusts the first visible row so the first period that failed the
    /// consistency check, or else the focused period, is visible.
    fn scroll_to_focused_period(&mut self, rows: &[PeriodRow], height: usize) -> usize {
        let target = self
            .highlighted
            .iter()
            .min()
            .copied()
            // The day note is always visible below the list, so focusing it
            // doesn't scroll.
            .or(self.focus().period());
        let row = target.and_then(|target| row_of(rows, target));
        self.viewport.first_period_row(row, rows.len(), height)
    }
}

/// The parts of the right panel inside its frame, from top to bottom.
struct PeriodPanelAreas {
    header: Rect,
    list: Rect,
    day_note_header: Rect,
    day_note: Rect,
    bottom_line: Rect,
    /// The width of the Notes input field: what's left between Project and
    /// the checkboxes, which end at the right padding.
    notes_width: usize,
}

impl PeriodPanelAreas {
    /// Lays out the panel's `inner` area: the period header and list, then
    /// the day note's header and input field, an empty line and the bottom
    /// line. The day note lines up with the bottom line's padding.
    fn of(inner: Rect) -> Self {
        let [header, list, day_note_header, day_note, _, bottom_line] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .areas(inner);
        Self {
            header,
            list,
            day_note_header: padded_block().inner(day_note_header),
            day_note: padded_block().inner(day_note),
            bottom_line,
            notes_width: usize::from(inner.width)
                .saturating_sub(NOTES_X + CHECKBOXES_WIDTH + usize::from(PANEL_PADDING.right)),
        }
    }
}

/// Returns a frameless block with the right panel's padding, shared by the day note
/// and the bottom line.
fn padded_block() -> Block<'static> {
    Block::new().padding(PANEL_PADDING)
}
