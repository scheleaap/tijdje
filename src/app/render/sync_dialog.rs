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
/// The dialog's width, unless the terminal is narrower; the table's time
/// columns share what its day and status columns leave.
const WIDTH: usize = 81;
/// The table's height in rows: the column headers and the day rows.
const TABLE_ROWS: usize = 1 + SHOWN_DAY_ROWS;
/// The table's height on a terminal too small for [`TABLE_ROWS`]: the
/// column headers and at least one day row.
const MIN_TABLE_ROWS: usize = 2;
/// The margin and the frame, above and below.
const CHROME_ROWS: usize = 2 + 2;
/// The width of a padded Dutch date, e.g. `ma  9 nov`.
const DAY_WIDTH: usize = 9;
/// Between the table's columns.
const COLUMN_SEPARATOR: &str = " │ ";
/// The width of [`COLUMN_SEPARATOR`].
const SEPARATOR_WIDTH: usize = 3;
/// The width of the status column at the table's right edge, after a gap
/// of one cell: a spinner, ✓ or ✗.
const STATUS_WIDTH: usize = 1;

/// Draws `dialog` centered on the whole frame.
pub(in crate::app) fn render_sync_dialog(frame: &mut Frame, dialog: &SyncDialog) {
    let max_width = frame.area().width.saturating_sub(SHADOW_OFFSET.0);
    let width = to_u16(WIDTH).min(max_width);
    let inner_width = usize::from(width).saturating_sub(DIALOG_CHROME_WIDTH);
    let radio = radio_lines(dialog.range_group(), dialog.range_focused());
    let error = error_lines(dialog, inner_width);
    // The radio group, a blank line, the error, a blank line and the buttons.
    let other_rows = radio.len() + 1 + error.len() + 2;
    let max_height = usize::from(frame.area().height.saturating_sub(SHADOW_OFFSET.1));
    let table_rows = max_height
        .saturating_sub(CHROME_ROWS + other_rows)
        .clamp(MIN_TABLE_ROWS, TABLE_ROWS);
    let lines: Vec<Line> = radio
        .into_iter()
        .chain([Line::raw("")])
        .chain(table_lines(dialog, inner_width, table_rows))
        .chain(error)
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

/// Returns the table's `rows` lines for `dialog`, `width` cells wide: a
/// spinner while comparing, an error row, highlighted, if it failed, "No
/// differences" without days to show, or else the column headers and the
/// day rows in view, the focused one in the selection colors, each with its
/// write status once the sync started.
fn table_lines(dialog: &SyncDialog, width: usize, rows: usize) -> Vec<Line<'static>> {
    let content = match dialog.comparison() {
        Comparison::Comparing { spinner, .. } => vec![Line::raw(format!(
            "{} Comparing with Moco…",
            spinner.frame()
        ))],
        Comparison::Failed(_) => vec![Line::styled(fit(COMPARISON_FAILED, width), HIGHLIGHTED)],
        Comparison::Compared { days, .. } if days.is_empty() => {
            vec![Line::raw("No differences")]
        }
        Comparison::Compared { .. } => {
            let columns = TimeColumns::of(width);
            std::iter::once(header_line(columns, width))
                .chain(dialog.shown_day_rows(rows - 1).into_iter().map(|row| {
                    let style = if row.focused { SELECTED } else { DIALOG };
                    let text = format!("{} {}", day_row(row.day, columns), status(dialog, row));
                    Line::styled(fit(&text, width), style)
                }))
                .collect()
        }
    };
    content
        .into_iter()
        .chain(std::iter::repeat(Line::raw("")))
        .take(rows)
        .collect()
}

/// The widths of the Tijdje and the Moco column: they share evenly what
/// the day and status columns leave of the table's width, the Moco column
/// taking an odd cell.
#[derive(Debug, Clone, Copy)]
struct TimeColumns {
    worked: usize,
    booked: usize,
}

impl TimeColumns {
    /// Returns the time columns of a table `width` cells wide.
    fn of(width: usize) -> Self {
        let fixed = DAY_WIDTH + 2 * SEPARATOR_WIDTH + 1 + STATUS_WIDTH;
        let both = width.saturating_sub(fixed);
        Self {
            worked: both / 2,
            booked: both - both / 2,
        }
    }

    /// Returns the width of both time columns with the separator between
    /// them, which an excluded day's reason spans.
    fn spanned(self) -> usize {
        self.worked + SEPARATOR_WIDTH + self.booked
    }
}

/// Returns the status column of `row`: during the sync a spinner while its
/// day is written, then ✓ or ✗; the error itself shows below the table.
fn status(dialog: &SyncDialog, row: ShownDayRow) -> String {
    match row.status {
        Some(WriteStatus::Writing(_)) => dialog.sync_spinner().frame().to_string(),
        Some(WriteStatus::Written) => "✓".to_owned(),
        Some(WriteStatus::Failed(_)) => "✗".to_owned(),
        Some(WriteStatus::Pending(_)) | None => " ".to_owned(),
    }
}

/// Returns the column headers, `width` cells wide and in the window's
/// heading color; the time columns' headers are right-aligned like their
/// values.
fn header_line(columns: TimeColumns, width: usize) -> Line<'static> {
    let TimeColumns { worked, booked } = columns;
    let text = format!(
        "{:<DAY_WIDTH$}{COLUMN_SEPARATOR}{:>worked$}{COLUMN_SEPARATOR}{:>booked$}",
        "Day", "Tijdje", "Moco"
    );
    Line::styled(fit(&text, width), DIALOG_TITLE)
}

/// Returns the row of `day` up to the status column: its padded Dutch
/// date, then its worked and booked time right-aligned in `columns`, or the
/// reason it is excluded across both.
fn day_row(day: &ComparedDay, columns: TimeColumns) -> String {
    let date = calendar::format_dutch(day.date);
    match &day.comparison {
        DayComparison::Differs { worked, booked } => format!(
            "{date}{COLUMN_SEPARATOR}{:>worked_width$}{COLUMN_SEPARATOR}{:>booked_width$}",
            worked.format_duration(),
            booked.format_duration(),
            worked_width = columns.worked,
            booked_width = columns.booked,
        ),
        DayComparison::Excluded { reason } => {
            format!("{date}{COLUMN_SEPARATOR}{}", fit(reason, columns.spanned()))
        }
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
