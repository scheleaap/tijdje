//! The left panel: the list of days with their worked time and balances.

use jiff::civil::Date;
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    text::{Line, Span},
    widgets::Paragraph,
};

use crate::app::render::style::{HEADER, PANEL, SELECTED, fit, panel_block};
use crate::app::{period_types, tracking::TrackingScreen};
use crate::domain::{
    DayIndicator, Minutes, PeriodType, Timesheet,
    calendar::{self, Separator},
};

const DATE_WIDTH: usize = 10;
const WORKED_WIDTH: usize = 6;
const DAY_BALANCE_WIDTH: usize = 7;
const TOTAL_BALANCE_WIDTH: usize = 8;

impl TrackingScreen {
    /// Draws the day list, the left panel, in `area`.
    pub(super) fn render_days(
        &mut self,
        frame: &mut Frame,
        area: Rect,
        timesheet: &Timesheet,
        today: Date,
    ) {
        let title = format!(" Days: {} ", self.selected_day().year());
        let block = panel_block(&title);
        let inner = block.inner(area);
        frame.render_widget(block, area);
        let [header, list] =
            Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).areas(inner);
        let header_text = day_columns("Date", "Worked", "Day", "Total", "");
        frame.render_widget(Paragraph::new(header_text).style(HEADER), header);

        let height = usize::from(list.height);
        let first = self
            .viewport
            .first_day(self.selected_day(), height, line_of);
        let width = usize::from(list.width);
        let rows: Vec<ListRow> = list_rows(first).take(height).collect();
        self.viewport
            .showed_days_until(rows.iter().rev().find_map(|&row| match row {
                ListRow::Day(date) => Some(date),
                ListRow::Separator(_, _) => None,
            }));
        let lines: Vec<Line> = rows
            .into_iter()
            .map(|row| match row {
                ListRow::Day(date) => self.day_line(date, width, timesheet, today),
                ListRow::Separator(Separator::Year, date) => {
                    Line::raw(year_separator(width, calendar::next_weekday(date).year()))
                }
                ListRow::Separator(_, _) => Line::raw("─".repeat(width)),
            })
            .collect();
        frame.render_widget(Paragraph::new(lines).style(PANEL), list);
    }

    fn day_line(
        &self,
        date: Date,
        width: usize,
        timesheet: &Timesheet,
        today: Date,
    ) -> Line<'static> {
        let style = if date == self.selected_day() {
            SELECTED
        } else {
            PANEL
        };
        Line::from(Span::styled(
            fit(&day_row_text(timesheet, date, today), width),
            style,
        ))
    }
}

/// Returns the left panel's row of `date`.
fn day_row_text(timesheet: &Timesheet, date: Date, today: Date) -> String {
    let worked = timesheet
        .worked_time_on(date)
        .map(Minutes::format_duration)
        .unwrap_or_default();
    let day_balance = timesheet
        .day_balance_on(date, today)
        .map(Minutes::format_balance)
        .unwrap_or_default();
    let total_balance = timesheet
        .total_balance_on(date, today)
        .map(Minutes::format_balance)
        .unwrap_or_default();
    let indicator = day_indicator_emoji(timesheet.day_indicator_on(date, today));
    day_columns(
        &calendar::format_dutch(date),
        &worked,
        &day_balance,
        &total_balance,
        indicator,
    )
}

/// Returns the day indicator right after the total balance.
fn day_indicator_emoji(indicator: Option<DayIndicator>) -> &'static str {
    match indicator {
        Some(DayIndicator::DayWarning) => "⚠️",
        Some(DayIndicator::Absence(absence)) => period_types::emoji(absence.into()),
        Some(DayIndicator::Free) => period_types::emoji(PeriodType::Free),
        None => "  ",
    }
}

/// Returns the left panel's columns.
fn day_columns(date: &str, worked: &str, day: &str, total: &str, indicator: &str) -> String {
    format!(
        " {date:<DATE_WIDTH$}{worked:>WORKED_WIDTH$} {day:>DAY_BALANCE_WIDTH$} {total:>TOTAL_BALANCE_WIDTH$}  {indicator}"
    )
}

/// Returns a double line with the new year in the middle, e.g. `═══ 2027 ═══`.
fn year_separator(width: usize, year: i16) -> String {
    let label = format!(" {year} ");
    let left = width.saturating_sub(label.len()) / 2;
    let right = width.saturating_sub(left + label.len());
    format!("{}{label}{}", "═".repeat(left), "═".repeat(right))
}

/// A line in the left panel's list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ListRow {
    Day(Date),
    /// The separator after this day.
    Separator(Separator, Date),
}

/// Returns the endless list of rows starting at day `first`.
fn list_rows(first: Date) -> impl Iterator<Item = ListRow> {
    std::iter::successors(Some(first), |&date| Some(calendar::next_weekday(date))).flat_map(
        |date| {
            let separator = calendar::separator_after(date);
            std::iter::once(ListRow::Day(date)).chain(
                (separator != Separator::None).then_some(ListRow::Separator(separator, date)),
            )
        },
    )
}

/// Returns the line on which `date` appears when the list starts at `first` (`first <= date`).
fn line_of(first: Date, date: Date) -> usize {
    list_rows(first)
        .position(|row| row == ListRow::Day(date))
        .expect("the list is endless and first <= date")
}
