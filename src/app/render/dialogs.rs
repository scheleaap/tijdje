//! Dialogs and global notifications, drawn over the panels.

use ratatui::{
    Frame,
    layout::{Alignment, Margin, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Clear, Padding, Paragraph},
};

use super::style::{
    BUTTON, DIALOG, DIALOG_TITLE, DISABLED_BUTTON, FIELD, FOCUSED_FIELD, NOTIFICATION, PANEL,
    SELECTED_BUTTON, SHADOW_OFFSET, fit, render_shadow, to_u16,
};
use crate::app::{
    Dialog,
    active_input::ActiveInput,
    dialog::{ButtonState, ShownButton},
};

/// The narrowest a dialog gets, in cells.
const DIALOG_MIN_WIDTH: usize = 40;
/// Space between the dialog's edge and its frame: (columns, rows).
const DIALOG_MARGIN: (u16, u16) = (2, 1);
/// A button's padding on both sides plus the gap to the next button.
const BUTTON_EXTRA_WIDTH: usize = 4;
/// The outer margin on both sides, and the frame with its padding.
pub(super) const DIALOG_CHROME_WIDTH: usize = 2 * DIALOG_MARGIN.0 as usize + 4;

/// A dialog's input field, shown below its message.
pub(in crate::app) struct DialogInput<'a> {
    pub(in crate::app) input: &'a mut ActiveInput,
    pub(in crate::app) focused: bool,
}

/// Draws `dialog` with button `selected` highlighted (none if `None`), and
/// `input` as a full-width input field below the message, with the cursor
/// in it while it has focus.
pub(in crate::app) fn render_dialog<A>(
    frame: &mut Frame,
    dialog: &Dialog<A>,
    selected: Option<usize>,
    input: Option<DialogInput>,
) {
    let title = format!(" {} ", dialog.title);
    let width = dialog_width(frame.area(), dialog, &title);
    let message = wrap(&dialog.message, width.saturating_sub(DIALOG_CHROME_WIDTH));
    let input_rows = usize::from(input.is_some());
    // Margin, frame, message, input field, blank line, buttons, frame, margin.
    let height = to_u16(message.len() + input_rows + 6);
    let area = centered(frame.area(), to_u16(width), height);
    let inner = render_dialog_frame(frame, area, title);

    let message_rows = message.len();
    let mut lines: Vec<Line> = message.into_iter().map(Line::raw).collect();
    if let Some(input) = input {
        lines.push(render_dialog_input(frame, inner, message_rows, input));
    }
    let buttons = button_spans(dialog, selected);
    lines.extend([Line::raw(""), Line::from(buttons).centered()]);
    frame.render_widget(Paragraph::new(lines).style(DIALOG), inner);
}

/// Returns the width of `dialog` with `title`: wide enough for its
/// message on one line, its buttons and its title, at least
/// `DIALOG_MIN_WIDTH`, but no wider than `screen` leaves room for.
fn dialog_width<A>(screen: Rect, dialog: &Dialog<A>, title: &str) -> usize {
    let buttons_width: usize = dialog
        .buttons
        .iter()
        .map(|(label, _)| Span::raw(*label).width() + BUTTON_EXTRA_WIDTH)
        .sum();
    let max_width = usize::from(screen.width.saturating_sub(SHADOW_OFFSET.0));
    (Span::raw(dialog.message.as_str()).width() + DIALOG_CHROME_WIDTH)
        .max(buttons_width + DIALOG_CHROME_WIDTH)
        .max(Span::raw(title).width() + DIALOG_CHROME_WIDTH)
        .max(DIALOG_MIN_WIDTH)
        .min(max_width)
}

/// Returns an area of `width` by `height` centered on `screen`.
pub(super) fn centered(screen: Rect, width: u16, height: u16) -> Rect {
    Rect {
        x: screen.width.saturating_sub(width) / 2,
        y: screen.height.saturating_sub(height) / 2,
        width,
        height,
    }
}

/// Draws the dialog's background with a shadow over `area`, and its frame
/// with `title` inside the margin. Returns the area inside the frame.
pub(super) fn render_dialog_frame(frame: &mut Frame, area: Rect, title: String) -> Rect {
    render_shadow(frame, area);
    frame.render_widget(Clear, area);
    frame.render_widget(Block::new().style(DIALOG), area);

    let frame_area = Rect {
        x: area.x + DIALOG_MARGIN.0,
        y: area.y + DIALOG_MARGIN.1,
        width: area.width.saturating_sub(2 * DIALOG_MARGIN.0),
        height: area.height.saturating_sub(2 * DIALOG_MARGIN.1),
    };
    let block = Block::bordered()
        .title(Span::styled(title, DIALOG_TITLE))
        .title_alignment(Alignment::Center)
        .padding(Padding::horizontal(1))
        .style(DIALOG);
    let inner = block.inner(frame_area);
    frame.render_widget(block, frame_area);
    inner
}

/// Returns the line of the dialog's input field, as wide as `inner`, and
/// puts the cursor in it while it has focus. The field is on the row after
/// the `message_rows` rows of the message.
fn render_dialog_input(
    frame: &mut Frame,
    inner: Rect,
    message_rows: usize,
    DialogInput { input, focused }: DialogInput,
) -> Line<'static> {
    let width = usize::from(inner.width);
    // One cell less, so the cursor at the end stays inside the field.
    let (text, column) = input.visible(width.saturating_sub(1));
    let style = if focused { FOCUSED_FIELD } else { FIELD };
    if focused {
        frame.set_cursor_position((inner.x + to_u16(column), inner.y + to_u16(message_rows)));
    }
    Line::from(Span::styled(fit(&text, width), style))
}

/// Returns the dialog's buttons in a row, with button `selected` highlighted.
fn button_spans<A>(dialog: &Dialog<A>, selected: Option<usize>) -> Vec<Span<'static>> {
    let buttons: Vec<ShownButton> = dialog
        .buttons
        .iter()
        .enumerate()
        .map(|(i, &(label, _))| ShownButton {
            label,
            state: if Some(i) == selected {
                ButtonState::Selected
            } else {
                ButtonState::Normal
            },
        })
        .collect();
    button_row(&buttons)
}

/// Returns `buttons` in a row, 2 cells apart. An enabled button's hotkey,
/// its first letter, is blue.
pub(super) fn button_row(buttons: &[ShownButton]) -> Vec<Span<'static>> {
    buttons
        .iter()
        .enumerate()
        .flat_map(|(i, button)| {
            let gap = (i > 0).then(|| Span::styled("  ", DIALOG));
            gap.into_iter().chain(button_label(*button))
        })
        .collect()
}

/// Returns the spans of `button`: its label with 1 cell of padding on both
/// sides, in the colors of its state.
fn button_label(button: ShownButton) -> Vec<Span<'static>> {
    let (style, hotkey_style) = match button.state {
        ButtonState::Normal => (BUTTON, BUTTON.fg(Color::Blue)),
        ButtonState::Selected => (SELECTED_BUTTON, SELECTED_BUTTON.fg(Color::Blue)),
        ButtonState::Disabled => (DISABLED_BUTTON, DISABLED_BUTTON),
    };
    std::iter::once(Span::styled(" ", style))
        .chain(label_with_hotkey(button.label, 0, style, hotkey_style))
        .chain([Span::styled(" ", style)])
        .collect()
}

/// Returns `label` in `style` with its letter at `hotkey`, a character
/// index, in `hotkey_style`.
pub(super) fn label_with_hotkey(
    label: &str,
    hotkey: usize,
    style: Style,
    hotkey_style: Style,
) -> [Span<'static>; 3] {
    let start = label
        .char_indices()
        .nth(hotkey)
        .map_or(label.len(), |(i, _)| i);
    let end = label[start..]
        .chars()
        .next()
        .map_or(start, |letter| start + letter.len_utf8());
    [
        Span::styled(label[..start].to_owned(), style),
        Span::styled(label[start..end].to_owned(), hotkey_style),
        Span::styled(label[end..].to_owned(), style),
    ]
}

/// Draws a global notification: `text` centered across the screen, floating over
/// the row just above the bottom border of the panels in `main`.
pub(super) fn render_notification(frame: &mut Frame, main: Rect, text: &str) {
    let width = (Span::raw(text).width() + 2).min(usize::from(main.width));
    let line = format!(" {} ", fit(text, width.saturating_sub(2)));
    let width = to_u16(width);
    let area = Rect {
        x: main.x + main.width.saturating_sub(width) / 2,
        y: main.bottom().saturating_sub(2),
        width,
        height: 1,
    };
    // A margin in the panel's colors keeps it apart from the cyan values on
    // the bottom line.
    let margin = area.outer(Margin::new(1, 0)).intersection(main);
    frame.render_widget(Clear, margin);
    frame.render_widget(Block::new().style(PANEL), margin);
    frame.render_widget(Paragraph::new(line).style(NOTIFICATION), area);
}

/// Wraps `text` at spaces into lines of at most `width` cells.
pub(super) fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in text.split(' ') {
        let line = lines.last_mut().expect("starts with one line");
        let needed = Span::raw(line.as_str()).width() + 1 + Span::raw(word).width();
        if line.is_empty() {
            line.push_str(word);
        } else if needed <= width {
            line.push(' ');
            line.push_str(word);
        } else {
            lines.push(word.to_owned());
        }
    }
    lines
}
