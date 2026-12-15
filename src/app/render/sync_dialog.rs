//! Drawing the "Sync with Moco" dialog: its radio group, its table and its
//! buttons.

use ratatui::{
    Frame,
    style::Color,
    text::{Line, Span},
    widgets::Paragraph,
};

use super::{
    dialogs::{button_row, centered, render_dialog_frame},
    style::{
        CHOSEN_RADIO, DIALOG, DIALOG_TITLE, HIGHLIGHTED, RADIO, SELECTED, SHADOW_OFFSET, fit,
        to_u16,
    },
};
use crate::{
    app::{
        radio_group::RadioGroup,
        sync_dialog::{Comparison, SHOWN_DAY_ROWS, SyncDialog, WriteStatus},
    },
    domain::{ComparedDay, DayComparison, Minutes, calendar},
};

const TITLE: &str = " Sync with Moco ";
/// The dialog's width: room for a day, its times or a reason.
const WIDTH: usize = 54;
/// The table's height in rows: the column headers and the day rows.
const TABLE_ROWS: usize = 1 + SHOWN_DAY_ROWS;
/// The margin, the frame, the blank lines around the table and the buttons.
const CHROME_ROWS: usize = 2 + 2 + 2 + 1;
/// The frames of the spinner, one per tick.
const SPINNER: [char; 10] = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];
/// The width of the Tijdje and Moco columns: enough for `10h00m`.
const TIME_WIDTH: usize = 6;
/// The width of a padded Dutch date, e.g. `ma  9 nov`.
const DAY_WIDTH: usize = 9;
/// Between the table's columns.
const COLUMN_SEPARATOR: &str = " │ ";

/// Draws `dialog` centered on the whole frame.
pub(in crate::app) fn render_sync_dialog(frame: &mut Frame, dialog: &SyncDialog) {
    let radios = radio_lines(&dialog.range, dialog.range_focused());
    let height = to_u16(radios.len() + TABLE_ROWS + CHROME_ROWS);
    let max_width = frame.area().width.saturating_sub(SHADOW_OFFSET.0);
    let width = to_u16(WIDTH).min(max_width);
    let area = centered(frame.area(), width, height);
    let inner = render_dialog_frame(frame, area, TITLE.to_owned());

    let mut lines = radios;
    lines.push(Line::raw(""));
    let mut table = table_lines(dialog, usize::from(inner.width));
    table.resize(TABLE_ROWS, Line::raw(""));
    lines.extend(table);
    lines.push(Line::raw(""));
    lines.push(Line::from(button_row(&dialog.buttons())).centered());
    frame.render_widget(Paragraph::new(lines).style(DIALOG), inner);
}

/// Returns the table's lines for `dialog`, `width` cells wide: a spinner
/// while comparing, the error, highlighted, if it failed, "No differences"
/// without days to show, or else the column headers and the day rows in
/// view, the focused one in the selection colors, each with its write
/// status once the sync started.
fn table_lines(dialog: &SyncDialog, width: usize) -> Vec<Line<'static>> {
    match &dialog.comparison {
        Comparison::Comparing { ticks, .. } => vec![Line::raw(format!(
            "{} Comparing with Moco…",
            SPINNER[ticks % SPINNER.len()]
        ))],
        Comparison::Failed(message) => vec![Line::styled(fit(message, width), HIGHLIGHTED)],
        Comparison::Compared(days) if days.is_empty() => vec![Line::raw("No differences")],
        Comparison::Compared(_) => std::iter::once(header_line())
            .chain(dialog.shown_day_rows().map(|(i, day)| {
                let style = if dialog.focused_row() == Some(i) {
                    SELECTED
                } else {
                    DIALOG
                };
                let row = format!("{}{}", day_row(day), status_suffix(dialog, i));
                Line::styled(fit(&row, width), style)
            }))
            .collect(),
    }
}

/// Returns what follows the row of the compared day at `index` during the
/// sync: a spinner while it is written, then ✓, or ✗ with Moco's message.
fn status_suffix(dialog: &SyncDialog, index: usize) -> String {
    match dialog.write_status(index) {
        Some(WriteStatus::Writing(_)) => {
            format!(" {}", SPINNER[dialog.sync_ticks() % SPINNER.len()])
        }
        Some(WriteStatus::Written) => " ✓".to_owned(),
        Some(WriteStatus::Failed(error)) => format!(" ✗ {error}"),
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
    let time = |minutes: Minutes| format!("{:>TIME_WIDTH$}", minutes.format_duration());
    match &day.comparison {
        DayComparison::Differs { worked, booked } => format!(
            "{date}{COLUMN_SEPARATOR}{}{COLUMN_SEPARATOR}{}",
            time(*worked),
            time(*booked)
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
            let (before, rest) = option.label.split_at(option.hotkey);
            let (hotkey, after) = rest.split_at(1);
            Line::from(vec![
                Span::styled(format!("{mark}{before}"), style),
                Span::styled(hotkey.to_owned(), style.fg(Color::Blue)),
                Span::styled(after.to_owned(), style),
            ])
        })
        .collect()
}
