//! Drawing the "Sync with Moco" dialog: its radio group, its table, the
//! error to show in full and its buttons.

use ratatui::{
    Frame,
    style::Color,
    text::{Line, Span},
    widgets::Paragraph,
};

use super::{
    dialogs::{
        DIALOG_CHROME_WIDTH, button_row, centered, label_with_hotkey, render_dialog_frame, wrap,
    },
    style::{
        CHOSEN_RADIO, DIALOG, DIALOG_TITLE, HIGHLIGHTED, RADIO, SELECTED, SHADOW_OFFSET, fit,
        to_u16,
    },
};
use crate::{
    app::{
        radio_group::RadioGroup,
        sync_dialog::{Comparison, SHOWN_DAY_ROWS, ShownDayRow, SyncDialog, WriteStatus},
    },
    domain::{ComparedDay, DayComparison, calendar},
};

const TITLE: &str = " Sync with Moco ";
/// The table's error row after a failed comparison; the error itself shows
/// below the table.
const COMPARISON_FAILED: &str = "✗ Comparing with Moco failed";
/// The dialog's width: room for a day, its times or a reason.
const WIDTH: usize = 54;
/// The table's height in rows: the column headers and the day rows.
const TABLE_ROWS: usize = 1 + SHOWN_DAY_ROWS;
/// The margin and the frame, above and below.
const CHROME_ROWS: usize = 2 + 2;
/// The width of the Tijdje column: enough for `10h00m`.
const TIME_WIDTH: usize = 6;
/// The width of the Moco column: enough for a booked time with seconds,
/// like `10h19m48s`, so the sync status stays in line.
const BOOKED_TIME_WIDTH: usize = 9;
/// The width of a padded Dutch date, e.g. `ma  9 nov`.
const DAY_WIDTH: usize = 9;
/// Between the table's columns.
const COLUMN_SEPARATOR: &str = " │ ";

/// Draws `dialog` centered on the whole frame.
pub(in crate::app) fn render_sync_dialog(frame: &mut Frame, dialog: &SyncDialog) {
    let max_width = frame.area().width.saturating_sub(SHADOW_OFFSET.0);
    let width = to_u16(WIDTH).min(max_width);
    let inner_width = usize::from(width).saturating_sub(DIALOG_CHROME_WIDTH);
    let lines: Vec<Line> = radio_lines(dialog.range_group(), dialog.range_focused())
        .into_iter()
        .chain([Line::raw("")])
        .chain(table_lines(dialog, inner_width))
        .chain(error_lines(dialog, inner_width))
        .chain([
            Line::raw(""),
            Line::from(button_row(&dialog.buttons())).centered(),
        ])
        .collect();
    let height = to_u16(lines.len() + CHROME_ROWS);
    let area = centered(frame.area(), width, height);
    let inner = render_dialog_frame(frame, area, TITLE.to_owned());
    frame.render_widget(Paragraph::new(lines).style(DIALOG), inner);
}

/// Returns the lines of the error to show in full, wrapped to `width`
/// cells, after a blank line; none without an error.
fn error_lines(dialog: &SyncDialog, width: usize) -> Vec<Line<'static>> {
    dialog.error().map_or_else(Vec::new, |error| {
        std::iter::once(Line::raw(""))
            .chain(wrap(&error.0, width).into_iter().map(Line::raw))
            .collect()
    })
}

/// Returns the table's [`TABLE_ROWS`] lines for `dialog`, `width` cells
/// wide: a spinner while comparing, an error row, highlighted, if it failed,
/// "No differences" without days to show, or else the column headers and
/// the day rows in view, the focused one in the selection colors, each with
/// its write status once the sync started.
fn table_lines(dialog: &SyncDialog, width: usize) -> Vec<Line<'static>> {
    let content = match dialog.comparison() {
        Comparison::Comparing { spinner, .. } => vec![Line::raw(format!(
            "{} Comparing with Moco…",
            spinner.frame()
        ))],
        Comparison::Failed(_) => vec![Line::styled(fit(COMPARISON_FAILED, width), HIGHLIGHTED)],
        Comparison::Compared { days, .. } if days.is_empty() => {
            vec![Line::raw("No differences")]
        }
        Comparison::Compared { .. } => std::iter::once(header_line())
            .chain(dialog.shown_day_rows().into_iter().map(|row| {
                let style = if row.focused { SELECTED } else { DIALOG };
                let text = format!("{}{}", day_row(row.day), status_suffix(dialog, row));
                Line::styled(fit(&text, width), style)
            }))
            .collect(),
    };
    content
        .into_iter()
        .chain(std::iter::repeat(Line::raw("")))
        .take(TABLE_ROWS)
        .collect()
}

/// Returns what follows `row` during the sync: a spinner while its day is
/// written, then ✓ or ✗; the error itself shows below the table.
fn status_suffix(dialog: &SyncDialog, row: ShownDayRow) -> String {
    match row.status {
        Some(WriteStatus::Writing(_)) => format!(" {}", dialog.sync_spinner().frame()),
        Some(WriteStatus::Written) => " ✓".to_owned(),
        Some(WriteStatus::Failed(_)) => " ✗".to_owned(),
        Some(WriteStatus::Pending(_)) | None => String::new(),
    }
}

/// Returns the column headers, in the window's heading color.
fn header_line() -> Line<'static> {
    Line::styled(
        format!(
            "{:<DAY_WIDTH$}{COLUMN_SEPARATOR}{:<TIME_WIDTH$}{COLUMN_SEPARATOR}Moco",
            "Day", "Tijdje"
        ),
        DIALOG_TITLE,
    )
}

/// Returns the row of `day`: its padded Dutch date, then its worked and
/// booked time, or the reason it is excluded.
fn day_row(day: &ComparedDay) -> String {
    let date = calendar::format_dutch(day.date);
    match &day.comparison {
        DayComparison::Differs { worked, booked } => format!(
            "{date}{COLUMN_SEPARATOR}{:>TIME_WIDTH$}{COLUMN_SEPARATOR}{:>BOOKED_TIME_WIDTH$}",
            worked.format_duration(),
            booked.format_duration()
        ),
        DayComparison::Excluded { reason } => format!("{date}{COLUMN_SEPARATOR}{reason}"),
    }
}

/// Returns a line per option of `group`: `(•)` if chosen, `( )` if not,
/// and the label with its hotkey in blue. While `focused`, the chosen option
/// is in the selection colors.
fn radio_lines<T>(group: &RadioGroup<T>, focused: bool) -> Vec<Line<'static>> {
    group
        .options
        .iter()
        .enumerate()
        .map(|(i, option)| {
            let chosen = i == group.chosen;
            let style = if chosen && focused {
                CHOSEN_RADIO
            } else {
                RADIO
            };
            let mark = if chosen { "(•) " } else { "( ) " };
            let label =
                label_with_hotkey(option.label, option.hotkey, style, style.fg(Color::Blue));
            Line::from(
                std::iter::once(Span::styled(mark, style))
                    .chain(label)
                    .collect::<Vec<_>>(),
            )
        })
        .collect()
}
