//! Drawing the "Sync with Moco" dialog and its radio group.

use ratatui::{
    Frame,
    style::Color,
    text::{Line, Span},
    widgets::Paragraph,
};

use super::{
    dialogs::{DIALOG_MIN_WIDTH, button_row, centered, render_dialog_frame},
    style::{CHOSEN_RADIO, DIALOG, RADIO, SHADOW_OFFSET, to_u16},
};
use crate::app::{radio_group::RadioGroup, sync_dialog::SyncDialog};

const TITLE: &str = " Sync with Moco ";
/// The table's height in rows: about a week and a half of days.
const TABLE_ROWS: usize = 6;
/// The margin, the frame, the blank lines around the table and the buttons.
const CHROME_ROWS: usize = 2 + 2 + 2 + 1;

/// Draws `dialog` centered on the whole frame.
pub(in crate::app) fn render_sync_dialog(frame: &mut Frame, dialog: &SyncDialog) {
    let radios = radio_lines(&dialog.range, dialog.range_focused());
    let height = to_u16(radios.len() + TABLE_ROWS + CHROME_ROWS);
    let max_width = frame.area().width.saturating_sub(SHADOW_OFFSET.0);
    let width = to_u16(DIALOG_MIN_WIDTH).min(max_width);
    let area = centered(frame.area(), width, height);
    let inner = render_dialog_frame(frame, area, TITLE.to_owned());

    let mut lines = radios;
    // The table stays empty until a comparison with Moco fills it.
    lines.extend(std::iter::repeat_n(Line::raw(""), TABLE_ROWS + 2));
    lines.push(Line::from(button_row(&dialog.buttons())).centered());
    frame.render_widget(Paragraph::new(lines).style(DIALOG), inner);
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
